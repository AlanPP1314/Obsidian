//! Wafer map domain model and merge rules.

use std::collections::BTreeMap;

#[derive(Clone, Debug, PartialEq)]
pub struct WaferDie {
    pub row: i32,
    pub col: i32,
    pub x: f64,
    pub y: f64,
    pub bin_code: i32,
    pub bin_name: String,
    pub result: String,
}

impl WaferDie {
    pub fn new(row: i32, col: i32, bin_code: i32, result: impl Into<String>) -> Self {
        Self {
            row,
            col,
            x: col as f64,
            y: row as f64,
            bin_code,
            bin_name: String::new(),
            result: result.into(),
        }
    }

    pub fn key(&self) -> (i32, i32) {
        (self.row, self.col)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct WaferMapData {
    pub source_file: String,
    pub wafer_id: String,
    pub lot_id: String,
    pub flat_orientation: String,
    pub die_size: (f64, f64),
    pub rows: i32,
    pub cols: i32,
    pub total_dies: usize,
    pub pass_count: usize,
    pub fail_count: usize,
    pub die_data: BTreeMap<(i32, i32), WaferDie>,
    pub bin_summary: BTreeMap<i32, usize>,
    pub metadata: BTreeMap<String, String>,
}

impl WaferMapData {
    pub fn new(source_file: impl Into<String>) -> Self {
        Self {
            source_file: source_file.into(),
            wafer_id: String::new(),
            lot_id: String::new(),
            flat_orientation: String::new(),
            die_size: (0.0, 0.0),
            rows: 0,
            cols: 0,
            total_dies: 0,
            pass_count: 0,
            fail_count: 0,
            die_data: BTreeMap::new(),
            bin_summary: BTreeMap::new(),
            metadata: BTreeMap::new(),
        }
    }

    pub fn yield_rate(&self) -> f64 {
        if self.total_dies > 0 {
            (self.pass_count as f64 / self.total_dies as f64 * 100.0 * 100.0).round() / 100.0
        } else {
            0.0
        }
    }

    pub fn insert(&mut self, die: WaferDie) {
        self.die_data.insert(die.key(), die);
    }

    pub fn recalculate_stats(&mut self) {
        self.total_dies = self.die_data.len();
        self.pass_count = self
            .die_data
            .values()
            .filter(|d| d.result.eq_ignore_ascii_case("pass"))
            .count();
        self.fail_count = self
            .die_data
            .values()
            .filter(|d| d.result.eq_ignore_ascii_case("fail"))
            .count();
        self.bin_summary.clear();
        for die in self.die_data.values() {
            *self.bin_summary.entry(die.bin_code).or_insert(0) += 1;
        }
        if !self.die_data.is_empty() {
            if self.rows == 0 {
                self.rows = self.die_data.keys().map(|(r, _)| *r).max().unwrap_or(0) + 1;
            }
            if self.cols == 0 {
                self.cols = self.die_data.keys().map(|(_, c)| *c).max().unwrap_or(0) + 1;
            }
        }
    }

    /// Original merge semantics: any fail wins; all-pass wins unless there is
    /// an all-empty position; all-empty positions are dropped.
    pub fn merge(
        maps: &[WaferMapData],
        offsets: &BTreeMap<usize, (i32, i32)>,
    ) -> Result<Self, WaferError> {
        let Some(first) = maps.first() else {
            return Err(WaferError::Message(
                "至少需要一个 Map 文件进行合并".to_string(),
            ));
        };
        for (i, map) in maps.iter().enumerate() {
            if map.wafer_id != first.wafer_id {
                return Err(WaferError::Message(format!(
                    "Wafer ID 不一致: 文件 {i} 的 Wafer ID '{}' 与第一个文件的 Wafer ID '{}' 不匹配",
                    map.wafer_id, first.wafer_id
                )));
            }
        }

        let mut positions: BTreeMap<(i32, i32), BTreeMap<usize, String>> = BTreeMap::new();
        for (map_idx, map) in maps.iter().enumerate() {
            let (dr, dc) = offsets.get(&map_idx).copied().unwrap_or((0, 0));
            for ((row, col), die) in &map.die_data {
                positions
                    .entry((row + dr, col + dc))
                    .or_default()
                    .insert(map_idx, die.result.to_ascii_lowercase());
            }
        }

        let mut merged = WaferMapData::new(
            maps.iter()
                .map(|m| m.source_file.as_str())
                .collect::<Vec<_>>()
                .join("; "),
        );
        merged.wafer_id = first.wafer_id.clone();
        for ((row, col), by_map) in positions {
            let has_fail = by_map.values().any(|r| r == "fail");
            let has_pass = by_map.values().any(|r| r == "pass");
            let has_other = by_map.values().any(|r| r.is_empty());
            let (bin, result) = if has_fail {
                (2, "Fail")
            } else if has_pass && !has_other {
                (1, "Pass")
            } else if has_other && !has_pass {
                continue;
            } else {
                (1, "Pass")
            };
            merged.insert(WaferDie::new(row, col, bin, result));
        }
        merged.recalculate_stats();
        Ok(merged)
    }
}

#[derive(Debug, thiserror::Error)]
pub enum WaferError {
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
    #[error("CSV error: {0}")]
    Csv(#[from] ft_io::CsvError),
    #[error("unsupported wafer format: {0}")]
    Unsupported(String),
    #[error("invalid wafer data: {0}")]
    Invalid(String),
    #[error("{0}")]
    Message(String),
}
