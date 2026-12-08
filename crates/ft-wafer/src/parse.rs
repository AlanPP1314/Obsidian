//! Wafer format detection and parsers.

use std::collections::BTreeMap;
use std::path::Path;

use crate::model::{WaferDie, WaferError, WaferMapData};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WaferFormat {
    Csv,
    AutoTxt,
    MergedTxt,
    Semi,
    KlaTel,
    Sp4526,
    KlaMatrix,
    Sum,
}

pub fn detect_format(path: &Path, content: &str) -> WaferFormat {
    let ext = path
        .extension()
        .map(|e| e.to_string_lossy().to_ascii_lowercase())
        .unwrap_or_default();
    let upper = content.to_ascii_uppercase();
    if ext == "sum" {
        return WaferFormat::Sum;
    }
    if ext == "csv" && (upper.contains("X") || upper.contains("COL")) {
        return WaferFormat::Csv;
    }
    if upper.contains("# WAFER MAP - MERGED") {
        return WaferFormat::MergedTxt;
    }
    if upper.contains("# WAFER MAP") || upper.contains("# LOT ID") {
        return WaferFormat::MergedTxt;
    }
    if upper.contains("DEVICE:FQC") && upper.contains("ROWDATA:") {
        return WaferFormat::Sp4526;
    }
    if upper.contains("DEVICE NAME") && upper.contains("BIN") && upper.contains("WAFER ID") {
        return WaferFormat::KlaMatrix;
    }
    if upper.contains("ROW") && upper.contains("COL") && upper.contains("RESULT") {
        return WaferFormat::KlaTel;
    }
    if upper.contains("# WAFER") || upper.contains("# LOT") {
        return WaferFormat::Semi;
    }
    WaferFormat::AutoTxt
}

pub fn parse_file(path: impl AsRef<Path>) -> Result<WaferMapData, WaferError> {
    let path = path.as_ref();
    let bytes = std::fs::read(path)?;
    let text = ft_io::decode_auto(&bytes).text;
    let mut map = parse_text(path, &text)?;
    map.source_file = path.to_string_lossy().into_owned();
    map.recalculate_stats();
    Ok(map)
}

pub fn parse_text(path: &Path, text: &str) -> Result<WaferMapData, WaferError> {
    let mut map = match detect_format(path, text) {
        WaferFormat::Csv => parse_csv(path, text),
        WaferFormat::MergedTxt => parse_merged(path, text),
        WaferFormat::Semi => parse_semi(path, text),
        WaferFormat::KlaTel => parse_kla_tel(path, text),
        WaferFormat::Sp4526 => parse_sp4526(path, text),
        WaferFormat::Sum => parse_sum(path, text),
        WaferFormat::KlaMatrix => parse_kla_matrix(path, text),
        WaferFormat::AutoTxt => parse_auto(path, text),
    }?;
    map.recalculate_stats();
    Ok(map)
}

fn parse_i32(text: &str) -> Option<i32> {
    text.trim().parse::<f64>().ok().map(|v| v as i32)
}

fn parse_f64(text: &str) -> Option<f64> {
    text.trim().parse::<f64>().ok()
}

fn result_for_bin(bin: i32) -> &'static str {
    if bin == 1 {
        "Pass"
    } else {
        "Fail"
    }
}

fn parse_result_token(token: &str) -> (Option<String>, Option<i32>) {
    let up = token.trim().to_ascii_uppercase();
    match up.as_str() {
        "P" | "PASS" | "OK" | "TRUE" | "1" => (Some("Pass".into()), Some(1)),
        "F" | "FAIL" | "NG" | "FALSE" | "0" => (Some("Fail".into()), Some(2)),
        "N" | "NA" | "N/A" => (Some(String::new()), Some(0)),
        _ => (None, None),
    }
}

fn parse_csv(path: &Path, text: &str) -> Result<WaferMapData, WaferError> {
    let mut rows = ft_io::parse_csv(text, ',')?;
    if rows.iter().all(|r| r.len() <= 1) {
        rows = ft_io::parse_csv(text, ';')?;
    }
    let Some(header) = rows.first() else {
        return Err(WaferError::Invalid("empty CSV".into()));
    };
    let headers: Vec<String> = header
        .iter()
        .map(|h| h.trim().to_ascii_uppercase())
        .collect();
    let find = |names: &[&str]| headers.iter().position(|h| names.contains(&h.as_str()));
    let row_idx = find(&["ROW", "Y"]);
    let col_idx = find(&["COL", "X"]);
    let x_idx = find(&["X"]);
    let y_idx = find(&["Y"]);
    let result_idx = find(&["RESULT", "STATUS", "TEST_RESULT"]);
    let bin_idx = find(&["BIN", "BINCODE", "BIN_CODE"]);

    let mut map = WaferMapData::new(path.to_string_lossy().into_owned());
    for row in rows.iter().skip(1) {
        let get = |i: Option<usize>| i.and_then(|i| row.get(i)).map(|s| s.trim());
        let Some(row_value) = get(row_idx).and_then(parse_i32) else {
            continue;
        };
        let Some(col_value) = get(col_idx).and_then(parse_i32) else {
            continue;
        };
        let x = get(x_idx).and_then(parse_f64).unwrap_or(col_value as f64);
        let y = get(y_idx).and_then(parse_f64).unwrap_or(row_value as f64);
        let result = get(result_idx).unwrap_or("").to_string();
        let bin = get(bin_idx).and_then(parse_i32).unwrap_or_else(|| {
            if result.eq_ignore_ascii_case("pass") {
                1
            } else {
                2
            }
        });
        let result = if result.is_empty() {
            result_for_bin(bin).to_string()
        } else {
            result
        };
        let mut die = WaferDie::new(row_value, col_value, bin, result);
        die.x = x;
        die.y = y;
        map.insert(die);
    }
    Ok(map)
}

fn parse_auto(path: &Path, text: &str) -> Result<WaferMapData, WaferError> {
    let mut map = WaferMapData::new(path.to_string_lossy().into_owned());
    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let tokens: Vec<String> = if line.contains(',') && !line.contains(' ') {
            line.split(',').map(|s| s.trim().to_string()).collect()
        } else {
            line.split_whitespace().map(|s| s.to_string()).collect()
        };
        if tokens.len() < 2 {
            continue;
        }
        let Some(r) = parse_i32(&tokens[0]) else {
            continue;
        };
        let Some(c) = parse_i32(&tokens[1]) else {
            continue;
        };
        let (x, y, result, bin) = if tokens.len() >= 4 {
            let x = parse_f64(&tokens[2]).unwrap_or(c as f64);
            let y = parse_f64(&tokens[3]).unwrap_or(r as f64);
            let mut result = String::new();
            let mut bin = None;
            for token in tokens.iter().skip(4) {
                let (res, b) = parse_result_token(token);
                if let Some(res) = res {
                    result = res;
                }
                if let Some(b) = b {
                    bin = Some(b);
                }
            }
            (x, y, result, bin)
        } else if tokens.len() == 3 {
            let (res, b) = parse_result_token(&tokens[2]);
            if let Some(res) = res {
                (c as f64, r as f64, res, b)
            } else {
                let b = parse_i32(&tokens[2]);
                (c as f64, r as f64, String::new(), b)
            }
        } else {
            (c as f64, r as f64, String::new(), None)
        };
        let bin = bin.unwrap_or_else(|| {
            if result.eq_ignore_ascii_case("pass") {
                1
            } else {
                2
            }
        });
        let result = if result.is_empty() {
            result_for_bin(bin).to_string()
        } else {
            result
        };
        let mut die = WaferDie::new(r, c, bin, result);
        die.x = x;
        die.y = y;
        map.insert(die);
    }
    Ok(map)
}

fn parse_merged(path: &Path, text: &str) -> Result<WaferMapData, WaferError> {
    let mut map = WaferMapData::new(path.to_string_lossy().into_owned());
    let mut row_index = 0i32;
    for line in text.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with("# Wafer ID:") {
            map.wafer_id = trimmed.trim_start_matches("# Wafer ID:").trim().to_string();
            continue;
        }
        if trimmed.starts_with("# Lot ID:") {
            map.lot_id = trimmed.trim_start_matches("# Lot ID:").trim().to_string();
            continue;
        }
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        let tokens: Vec<&str> = trimmed.split_whitespace().collect();
        if tokens.is_empty() {
            continue;
        }
        for (col, token) in tokens.iter().enumerate() {
            let (result, bin) = match token.to_ascii_uppercase().as_str() {
                "1" => ("Pass", 1),
                "X" | "0" => ("Fail", 2),
                other => {
                    if let Some(b) = parse_i32(other) {
                        (result_for_bin(b), b)
                    } else {
                        continue;
                    }
                }
            };
            map.insert(WaferDie::new(row_index, col as i32, bin, result));
        }
        row_index += 1;
    }
    Ok(map)
}

fn parse_semi(path: &Path, text: &str) -> Result<WaferMapData, WaferError> {
    let mut map = WaferMapData::new(path.to_string_lossy().into_owned());
    for line in text.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with('#') {
            let body = trimmed.trim_start_matches('#').trim();
            if let Some((key, value)) = body.split_once(':') {
                let key = key.trim().to_ascii_lowercase();
                let value = value.trim().to_string();
                match key.as_str() {
                    "lot" | "lot id" => map.lot_id = value,
                    "wafer" | "wafer id" => map.wafer_id = value,
                    "flat" => map.flat_orientation = value,
                    "rows" => map.rows = parse_i32(&value).unwrap_or(0),
                    "cols" => map.cols = parse_i32(&value).unwrap_or(0),
                    "die size" => {
                        let parts: Vec<&str> = value.split(['x', '*', ',']).collect();
                        if parts.len() == 2 {
                            map.die_size = (
                                parse_f64(parts[0]).unwrap_or(0.0),
                                parse_f64(parts[1]).unwrap_or(0.0),
                            );
                        }
                    }
                    _ => {
                        map.metadata.insert(key, value);
                    }
                }
            }
            continue;
        }
        if trimmed.is_empty() {
            continue;
        }
        let tokens: Vec<&str> = trimmed
            .split([' ', '\t', ','])
            .filter(|s| !s.is_empty())
            .collect();
        if tokens.len() < 3 {
            continue;
        }
        let (Some(row), Some(col)) = (parse_i32(tokens[0]), parse_i32(tokens[1])) else {
            continue;
        };
        let (result_opt, bin_opt) = if let Some(b) = parse_i32(tokens[2]) {
            (None, Some(b))
        } else {
            parse_result_token(tokens[2])
        };
        let bin = bin_opt.unwrap_or(0);
        let result = result_opt.unwrap_or_else(|| result_for_bin(bin).to_string());
        let result = if result.is_empty() {
            result_for_bin(bin).to_string()
        } else {
            result
        };
        let mut die = WaferDie::new(row, col, bin, result);
        die.x = col as f64 * map.die_size.0;
        die.y = row as f64 * map.die_size.1;
        map.insert(die);
    }
    Ok(map)
}

fn parse_kla_tel(path: &Path, text: &str) -> Result<WaferMapData, WaferError> {
    let mut map = WaferMapData::new(path.to_string_lossy().into_owned());
    let mut lines = text
        .lines()
        .filter(|l| !l.trim().is_empty() && !l.trim().starts_with('#'));
    let Some(header) = lines.next() else {
        return Err(WaferError::Invalid("empty KLA/TEL file".into()));
    };
    let headers: Vec<String> = header
        .split(['\t', ' ', ','])
        .filter(|s| !s.is_empty())
        .map(|s| s.trim().to_ascii_uppercase())
        .collect();
    let find = |names: &[&str]| headers.iter().position(|h| names.contains(&h.as_str()));
    let row_idx = find(&["ROW", "Y"]);
    let col_idx = find(&["COL", "X"]);
    let x_idx = find(&["X"]);
    let y_idx = find(&["Y"]);
    let result_idx = find(&["RESULT", "STATUS", "TEST_RESULT"]);
    let bin_idx = find(&["BIN", "BINCODE", "BIN_CODE"]);
    for line in lines {
        let tokens: Vec<&str> = line
            .split(['\t', ' ', ','])
            .filter(|s| !s.is_empty())
            .collect();
        let get = |i: Option<usize>| i.and_then(|i| tokens.get(i)).copied();
        let (Some(row), Some(col)) = (
            get(row_idx).and_then(parse_i32),
            get(col_idx).and_then(parse_i32),
        ) else {
            continue;
        };
        let x = get(x_idx).and_then(parse_f64).unwrap_or(col as f64);
        let y = get(y_idx).and_then(parse_f64).unwrap_or(row as f64);
        let result = get(result_idx).unwrap_or("").to_string();
        let bin = get(bin_idx).and_then(parse_i32).unwrap_or_else(|| {
            if result.eq_ignore_ascii_case("pass") {
                1
            } else {
                2
            }
        });
        let mut die = WaferDie::new(
            row,
            col,
            bin,
            if result.is_empty() {
                result_for_bin(bin).into()
            } else {
                result
            },
        );
        die.x = x;
        die.y = y;
        map.insert(die);
    }
    Ok(map)
}

fn parse_sp4526(path: &Path, text: &str) -> Result<WaferMapData, WaferError> {
    let mut map = WaferMapData::new(path.to_string_lossy().into_owned());
    let mut row_index = 0i32;
    for line in text.lines() {
        let trimmed = line.trim();
        if let Some(value) = trimmed.strip_prefix("DEVICE:") {
            map.metadata
                .insert("device".into(), value.trim().to_string());
        }
        if let Some(value) = trimmed.strip_prefix("LOT:") {
            map.metadata.insert("lot".into(), value.trim().to_string());
        }
        if let Some(value) = trimmed.strip_prefix("WAFER:") {
            map.metadata
                .insert("wafer".into(), value.trim().to_string());
        }
        if let Some(body) = trimmed.strip_prefix("RowData:") {
            let tokens: Vec<&str> = body.split_whitespace().collect();
            for (col, token) in tokens.iter().enumerate() {
                if *token == "___" {
                    continue;
                }
                let Some(value) = parse_i32(token) else {
                    continue;
                };
                let (bin, result) = if value == 0 { (1, "Pass") } else { (2, "Fail") };
                map.insert(WaferDie::new(row_index, col as i32, bin, result));
            }
            row_index += 1;
        }
    }
    if let Some(lot) = map.metadata.get("lot") {
        map.lot_id = lot.clone();
    }
    if let Some(wafer) = map.metadata.get("wafer") {
        map.wafer_id = wafer.clone();
    }
    Ok(map)
}

fn parse_sum(path: &Path, text: &str) -> Result<WaferMapData, WaferError> {
    let mut map = WaferMapData::new(path.to_string_lossy().into_owned());
    let mut in_map = false;
    let mut row_index = 0i32;
    for line in text.lines() {
        let trimmed = line.trim();
        if trimmed.eq_ignore_ascii_case("[GPIB wafer map]")
            || trimmed.eq_ignore_ascii_case("[Wafer Map]")
            || trimmed.starts_with("[GPIB wafer map]")
        {
            in_map = true;
            continue;
        }
        if trimmed.starts_with('[') {
            in_map = false;
            continue;
        }
        if let Some(value) = trimmed.strip_prefix("Wafer_ID") {
            map.wafer_id = value.trim_start_matches(['=', ' ']).trim().to_string();
            continue;
        }
        if let Some(value) = trimmed.strip_prefix("Lot_No") {
            map.lot_id = value.trim_start_matches(['=', ' ']).trim().to_string();
            continue;
        }
        if !in_map || trimmed.is_empty() {
            continue;
        }
        for (col, ch) in trimmed.chars().enumerate() {
            let (bin, result) = match ch {
                '1' => (1, "Pass"),
                c if c.is_ascii_digit() => (c.to_digit(10).unwrap_or(0) as i32, "Fail"),
                _ => continue,
            };
            map.insert(WaferDie::new(row_index, col as i32, bin, result));
        }
        row_index += 1;
    }
    Ok(map)
}

fn parse_kla_matrix(path: &Path, text: &str) -> Result<WaferMapData, WaferError> {
    let mut map = WaferMapData::new(path.to_string_lossy().into_owned());
    for line in text.lines() {
        let trimmed = line.trim();
        if let Some((key, value)) = trimmed.split_once(':') {
            let key = key.trim().to_ascii_lowercase();
            let value = value.trim().to_string();
            match key.as_str() {
                "device name" => map.metadata.insert("device".into(), value),
                "wafer id" => {
                    map.wafer_id = value.clone();
                    map.metadata.insert("wafer".into(), value)
                }
                "lot no" | "lot" => {
                    map.lot_id = value.clone();
                    map.metadata.insert("lot".into(), value)
                }
                "rows" => {
                    map.rows = parse_i32(&value).unwrap_or(0);
                    None
                }
                "columns" => {
                    map.cols = parse_i32(&value).unwrap_or(0);
                    None
                }
                _ => None,
            };
        }
        let Some(row) = trailing_row(trimmed) else {
            continue;
        };
        let body_len = trimmed.len().saturating_sub(3);
        let body: String = trimmed.chars().take(body_len).collect();
        for (col, ch) in body.chars().enumerate() {
            let (bin, result) = match ch {
                '.' => (1, "Pass"),
                '0' => (1, "Fail"),
                'A'..='H' => (10 + (ch as i32 - 'A' as i32), "Fail"),
                'h'..='o' => (17 + (ch as i32 - 'h' as i32), "Fail"),
                'a'..='g' => (10 + (ch as i32 - 'a' as i32), "Fail"),
                c if c.is_ascii_digit() => (c.to_digit(10).unwrap_or(0) as i32, "Fail"),
                _ => continue,
            };
            map.insert(WaferDie::new(row, col as i32 + 1, bin, result));
        }
    }
    Ok(map)
}

fn trailing_row(line: &str) -> Option<i32> {
    let suffix: String = line
        .chars()
        .rev()
        .take(3)
        .collect::<Vec<_>>()
        .into_iter()
        .rev()
        .collect();
    if suffix.len() == 3 && suffix.chars().all(|c| c.is_ascii_digit()) {
        suffix.parse::<i32>().ok().filter(|v| (1..=146).contains(v))
    } else {
        None
    }
}

pub fn merge_maps(
    maps: &[WaferMapData],
    offsets: &BTreeMap<usize, (i32, i32)>,
) -> Result<WaferMapData, WaferError> {
    WaferMapData::merge(maps, offsets)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_csv_and_auto() {
        assert_eq!(
            detect_format(Path::new("a.csv"), "ROW,COL,RESULT\n1,1,Pass\n"),
            WaferFormat::Csv
        );
        assert_eq!(
            detect_format(Path::new("a.txt"), "1 2 3 4\n"),
            WaferFormat::AutoTxt
        );
    }

    #[test]
    fn parses_csv() {
        let path = Path::new("wafer.csv");
        let map = parse_text(
            path,
            "ROW,COL,X,Y,RESULT,BIN\n1,1,10.0,20.0,Pass,1\n1,2,20.0,20.0,Fail,2\n",
        )
        .unwrap();
        assert_eq!(map.total_dies, 2);
        assert_eq!(map.pass_count, 1);
        assert_eq!(map.fail_count, 1);
        assert_eq!(map.yield_rate(), 50.0);
        assert_eq!(map.die_data.get(&(1, 1)).unwrap().x, 10.0);
    }

    #[test]
    fn merge_fail_wins_and_empty_positions_drop() {
        let mut a = WaferMapData::new("a");
        a.insert(WaferDie::new(0, 0, 1, "Pass"));
        a.insert(WaferDie::new(0, 1, 1, "Pass"));
        let mut b = WaferMapData::new("b");
        b.insert(WaferDie::new(0, 0, 2, "Fail"));
        b.insert(WaferDie::new(0, 2, 0, ""));
        let merged = WaferMapData::merge(&[a, b], &BTreeMap::new()).unwrap();
        assert_eq!(merged.die_data.len(), 2);
        assert_eq!(merged.die_data.get(&(0, 0)).unwrap().result, "Fail");
        assert_eq!(merged.die_data.get(&(0, 1)).unwrap().result, "Pass");
        assert_eq!(merged.die_data.get(&(0, 2)), None);
    }
}
