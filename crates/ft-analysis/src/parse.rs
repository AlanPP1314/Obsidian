//! Standard/manual/minimal report parsing.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use ft_api::Diagnostic;
use ft_io::{classify_cell, decode_auto, parse_csv, parse_measurement, ParsedCell};
use ft_store::{build_store, BuildRequest, ColumnarStore, RowInput, DEFAULT_GROUP_BYTES};

use crate::error::AnalysisError;
use crate::model::{HeaderInfo, ParsedReport, TestItem};
pub type Parsed = ParsedReport;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReportFormat {
    Standard,
    Manual,
    Minimal,
}

pub fn detect_format(text: &str) -> ReportFormat {
    let upper = text.to_ascii_uppercase();
    if upper.contains("MANUAL TEST REPORT") {
        return ReportFormat::Manual;
    }
    if upper.contains("AUTO TEST REPORT") {
        return ReportFormat::Standard;
    }
    let keywords = [
        "RESULT",
        "UUT",
        "SITE",
        "HARDBIN",
        "HARD_BIN",
        "SOFTBIN",
        "SOFT_BIN",
        "LOT NO",
        "DEVICE NAME",
        "EN#",
        "BIN",
        "TEST ITEM",
    ];
    if keywords.iter().filter(|k| upper.contains(*k)).count() >= 4 {
        ReportFormat::Standard
    } else {
        ReportFormat::Minimal
    }
}

pub fn parse_report(
    source_path: impl AsRef<Path>,
    cache_path: impl AsRef<Path>,
) -> Result<ParsedReport, AnalysisError> {
    let source_path = source_path.as_ref().to_path_buf();
    let bytes = std::fs::read(&source_path)?;
    let decoded = decode_auto(&bytes);
    let mut diagnostics = Vec::new();
    if decoded.had_invalid_bytes {
        diagnostics.push(Diagnostic::warning(
            "encoding.invalid_bytes",
            format!(
                "文件包含无法按 {} 解码的字节，已按 errors=ignore 丢弃",
                decoded.encoding
            ),
        ));
    }

    let format = detect_format(&decoded.text);
    let mut rows = parse_csv(&decoded.text, ',')?;
    if rows.iter().all(|r| r.len() <= 1) {
        rows = parse_csv(&decoded.text, ';')?;
    }
    if rows.iter().all(|r| r.len() <= 1) {
        rows = parse_csv(&decoded.text, '\t')?;
    }
    if rows.is_empty() {
        return Err(AnalysisError::Parse("empty report".into()));
    }

    let (header, test_items, row_inputs) = match format {
        ReportFormat::Standard | ReportFormat::Manual => parse_standard(&rows, &source_path)?,
        ReportFormat::Minimal => parse_minimal(&rows, &source_path)?,
    };
    if test_items.is_empty() {
        return Err(AnalysisError::Parse("no test items found".into()));
    }

    let item_numbers: Vec<i64> = test_items.iter().map(|i| i.item_number as i64).collect();
    let store = match ColumnarStore::open(cache_path.as_ref(), Some(&source_path)) {
        Ok(store) => store,
        Err(_) => {
            let request = BuildRequest {
                cache_path: cache_path.as_ref(),
                source_path: &source_path,
                item_numbers: &item_numbers,
                rows: &row_inputs,
                preserve_strings: false,
                group_bytes: DEFAULT_GROUP_BYTES,
            };
            build_store(&request)?
        }
    };

    Ok(ParsedReport {
        source_path,
        header,
        test_items,
        store: std::sync::Arc::new(store),
        diagnostics,
    })
}

fn parse_standard(
    rows: &[Vec<String>],
    source_path: &Path,
) -> Result<(HeaderInfo, Vec<TestItem>, Vec<RowInput>), AnalysisError> {
    let result_row = rows
        .iter()
        .position(|row| {
            row.iter()
                .any(|c| c.trim() == "Result" || c.trim().eq_ignore_ascii_case("result"))
        })
        .ok_or_else(|| AnalysisError::Parse("Result row not found".into()))?;

    let names = &rows[result_row];
    let start_col = 2usize;
    let mut last_col = names.len().saturating_sub(1);
    while last_col > start_col && names.get(last_col).is_none_or(|s| s.trim().is_empty()) {
        last_col -= 1;
    }
    if last_col < start_col {
        return Err(AnalysisError::Parse("no test item columns".into()));
    }

    let lower_row = rows.get(result_row + 1);
    let upper_row = rows.get(result_row + 2);
    let mut test_items = Vec::new();
    for (offset, col) in (start_col..=last_col).enumerate() {
        let name = names
            .get(col)
            .map(|s| s.trim())
            .filter(|s| !s.is_empty())
            .map(str::to_string)
            .unwrap_or_else(|| format!("Item {}", offset + 1));
        let lower_limit = lower_row
            .and_then(|r| r.get(col))
            .and_then(|s| parse_measurement(Some(s)));
        let upper_limit = upper_row
            .and_then(|r| r.get(col))
            .and_then(|s| parse_measurement(Some(s)));
        test_items.push(TestItem {
            item_number: (offset + 1) as u32,
            name,
            lower_limit,
            upper_limit,
            unit: None,
            description: None,
        });
    }

    let meta = find_meta_columns(rows, result_row);
    let header = extract_header_info(rows, result_row, source_path);

    let mut inputs = Vec::new();
    for row in rows.iter().skip(result_row + 3) {
        if row.len() < 2 || row[0].trim().is_empty() {
            continue;
        }
        let values: Vec<Option<String>> = (start_col..=last_col)
            .map(|col| row.get(col).cloned())
            .collect();
        inputs.push(RowInput {
            values,
            result: Some(row[0].trim().to_string()),
            uut: row.get(1).cloned(),
            site: meta.site.and_then(|i| row.get(i).cloned()),
            hard_bin: meta.hard.and_then(|i| row.get(i).cloned()),
            soft_bin: meta.soft.and_then(|i| row.get(i).cloned()),
        });
    }

    Ok((header, test_items, inputs))
}

fn parse_minimal(
    rows: &[Vec<String>],
    source_path: &Path,
) -> Result<(HeaderInfo, Vec<TestItem>, Vec<RowInput>), AnalysisError> {
    let header_row = rows
        .first()
        .ok_or_else(|| AnalysisError::Parse("empty report".into()))?;
    let result_col = header_row
        .iter()
        .position(|c| c.trim().eq_ignore_ascii_case("result"));
    let (start, end) = if let Some(rc) = result_col {
        if rc == 0 {
            (1, header_row.len())
        } else {
            (0, header_row.len())
        }
    } else {
        (0, header_row.len())
    };
    if end <= start {
        return Err(AnalysisError::Parse("no measurement columns".into()));
    }

    let test_items: Vec<TestItem> = (start..end)
        .enumerate()
        .map(|(i, col)| TestItem {
            item_number: (i + 1) as u32,
            name: header_row
                .get(col)
                .map(|s| s.trim())
                .filter(|s| !s.is_empty())
                .map(str::to_string)
                .unwrap_or_else(|| format!("Item {}", i + 1)),
            lower_limit: None,
            upper_limit: None,
            unit: None,
            description: None,
        })
        .collect();

    let mut inputs = Vec::new();
    for row in rows.iter().skip(1) {
        if row.iter().all(|c| c.trim().is_empty()) {
            continue;
        }
        let values: Vec<Option<String>> = (start..end).map(|col| row.get(col).cloned()).collect();
        inputs.push(RowInput {
            values,
            result: result_col.and_then(|i| row.get(i).cloned()),
            uut: None,
            site: None,
            hard_bin: None,
            soft_bin: None,
        });
    }

    let header = HeaderInfo {
        lot_no: filename_lot(source_path),
        ..Default::default()
    };
    Ok((header, test_items, inputs))
}

#[derive(Default)]
struct MetaColumns {
    site: Option<usize>,
    hard: Option<usize>,
    soft: Option<usize>,
}

fn find_meta_columns(rows: &[Vec<String>], result_row: usize) -> MetaColumns {
    let mut meta = MetaColumns::default();
    for row in rows.iter().take(result_row + 1) {
        for (i, cell) in row.iter().enumerate() {
            let key = normalize_key(cell);
            if meta.site.is_none() && key == "site" {
                meta.site = Some(i);
            } else if meta.hard.is_none() && (key == "hardbin" || key == "hard_bin") {
                meta.hard = Some(i);
            } else if meta.soft.is_none() && (key == "softbin" || key == "soft_bin") {
                meta.soft = Some(i);
            }
        }
    }
    meta
}

fn extract_header_info(rows: &[Vec<String>], result_row: usize, source_path: &Path) -> HeaderInfo {
    let mut header = HeaderInfo::default();
    for row in rows.iter().take(result_row) {
        for cell in row {
            if let Some((key, value)) = cell.split_once(':') {
                if !key.trim().is_empty() && !value.trim().is_empty() {
                    header
                        .metadata
                        .insert(normalize_key(key), value.trim().to_string());
                }
            }
        }
        for pair in row.windows(2) {
            let key = normalize_key(&pair[0]);
            let value = pair[1].trim();
            if !key.is_empty() && !value.is_empty() && key.len() < 40 {
                header
                    .metadata
                    .entry(key)
                    .or_insert_with(|| value.to_string());
            }
        }
    }

    let get = |needle: &str| {
        header
            .metadata
            .iter()
            .find(|(k, _)| k.contains(needle))
            .map(|(_, v)| v.clone())
            .unwrap_or_default()
    };
    header.device_name = get("device");
    header.lot_no = get("lot");
    header.en_number = get("en");
    header.date = get("date");
    header.time_start = get("time");
    if header.lot_no.is_empty() {
        header.lot_no = filename_lot(source_path);
    }
    header
}

fn normalize_key(value: &str) -> String {
    value
        .trim()
        .to_ascii_lowercase()
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || *c == '_')
        .collect()
}

fn filename_lot(path: &Path) -> String {
    let stem = path
        .file_stem()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_default();
    for token in stem.split(['_', '-', '.', ' ']) {
        if token.to_ascii_uppercase().starts_with("LOT") && token.len() > 3 {
            return token.to_string();
        }
    }
    String::new()
}

/// Public helper for CLI/tests that want to inspect classification without I/O.
pub fn classify_measurement(text: &str) -> Option<f64> {
    parse_measurement(Some(text))
}

pub fn cell_kind(text: &str) -> ParsedCell {
    classify_cell(Some(text))
}

pub fn source_cache_path(source_path: impl AsRef<Path>) -> PathBuf {
    ft_store::default_cache_path(source_path)
}

pub fn parse_header_pairs(rows: &[Vec<String>]) -> BTreeMap<String, String> {
    let mut out = BTreeMap::new();
    for row in rows {
        for pair in row.windows(2) {
            if !pair[0].trim().is_empty() && !pair[1].trim().is_empty() {
                out.entry(normalize_key(&pair[0]))
                    .or_insert_with(|| pair[1].trim().to_string());
            }
        }
    }
    out
}
