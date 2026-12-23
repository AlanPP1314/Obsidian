//! Serialized data-transfer objects shared by UI, CLI and scripts.
//!
//! Field names intentionally mirror the original Python dictionaries where
//! practical, so CLI output can be diffed against the legacy analyzer.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use ft_domain::{DatasetId, Diagnostic, ItemId, SeriesStats};

use crate::commands::GroupBy;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct TestItemInfo {
    pub item_number: u32,
    pub name: String,
    pub lower_limit: Option<f64>,
    pub upper_limit: Option<f64>,
    pub unit: Option<String>,
    pub description: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct TestItemSeriesDto {
    pub dataset: DatasetId,
    pub test_item: ItemId,
    pub test_name: String,
    pub lower_limit: Option<f64>,
    pub upper_limit: Option<f64>,
    pub unit: Option<String>,
    pub x: Vec<f64>,
    pub values: Vec<Option<f64>>,
    pub results: Vec<String>,
    pub groups: Vec<String>,
    pub timestamps: Vec<Option<u64>>,
    pub statistics: SeriesStats,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct FileSummaryDto {
    pub filename: String,
    pub device_name: String,
    pub lot_no: String,
    pub en_number: String,
    pub date: String,
    pub total_parts: usize,
    pub pass_parts: usize,
    pub pass_rate: f64,
    pub test_items_count: usize,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct BinStatDto {
    pub filename: String,
    pub hard_bin: BTreeMap<i32, usize>,
    pub soft_bin: BTreeMap<i32, usize>,
    pub total_results: usize,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct SiteSeriesDto {
    pub dataset: DatasetId,
    pub test_item: Option<ItemId>,
    pub sites: Vec<i32>,
    pub site_values: BTreeMap<i32, Vec<f64>>,
    pub site_results: BTreeMap<i32, Vec<String>>,
    pub site_rows: BTreeMap<i32, Vec<usize>>,
    pub lower_limit: Option<f64>,
    pub upper_limit: Option<f64>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct DistributionDto {
    pub dataset: DatasetId,
    pub test_item: ItemId,
    pub test_name: String,
    pub lower_limit: Option<f64>,
    pub upper_limit: Option<f64>,
    pub unit: Option<String>,
    pub values: Vec<f64>,
    pub results: Vec<String>,
    pub statistics: SeriesStats,
    pub bin_count: usize,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct LotSummaryRow {
    pub filename: String,
    pub lot_no: String,
    pub device_name: String,
    pub date: String,
    pub total_parts: usize,
    pub pass_parts: usize,
    pub fail_parts: usize,
    pub yield_rate: f64,
    pub hard_bin: BTreeMap<i32, usize>,
    pub soft_bin: BTreeMap<i32, usize>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct LotSummaryDto {
    pub group_by: GroupBy,
    pub rows: Vec<LotSummaryRow>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ParseOutcomeDto {
    pub file: String,
    pub dataset: DatasetId,
    pub test_items: Vec<TestItemInfo>,
    pub n_rows: usize,
    pub diagnostics: Vec<Diagnostic>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct WaferDieDto {
    pub row: i32,
    pub col: i32,
    pub x: f64,
    pub y: f64,
    pub bin_code: i32,
    pub bin_name: String,
    pub result: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct WaferMapDto {
    pub source_file: String,
    pub wafer_id: String,
    pub lot_id: String,
    pub rows: i32,
    pub cols: i32,
    pub total_dies: usize,
    pub pass_count: usize,
    pub fail_count: usize,
    pub yield_rate: f64,
    pub bin_summary: BTreeMap<i32, usize>,
    pub dies: Vec<WaferDieDto>,
}
