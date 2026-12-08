//! FTCOL v2 header structures. Field names mirror `columnar_store.py` so
//! caches produced by the Python application remain readable.

use serde::{Deserialize, Serialize};

pub const MAGIC: &[u8; 8] = b"FTCOL\x01\x00\x00";
pub const FORMAT_VERSION: u32 = 2;
pub const MAGIC_LEN: usize = 8;
pub const DEFAULT_GROUP_BYTES: usize = 16 * 1024 * 1024;
pub const MAX_SCALE_DECIMALS: usize = 6;
pub const UUT_NULL: i32 = -2147483648;
pub const SITE_NULL: i32 = -1;
pub const DICT_NULL: i16 = -1;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct SourceInfo {
    pub path: String,
    pub size: u64,
    pub mtime: f64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Segment {
    pub values: [i64; 2],
    #[serde(default)]
    pub bitmap: Option<[i64; 2]>,
    #[serde(default)]
    pub str_rows: Option<[i64; 2]>,
    #[serde(default)]
    pub str_codes: Option<[i64; 2]>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ColumnMeta {
    pub item_number: i64,
    pub kind: String,
    pub scale: i64,
    pub null_count: usize,
    pub has_strings: bool,
    pub string_vocab: Vec<String>,
    pub segments: Vec<Segment>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct RowMeta {
    pub result_vocab: Vec<String>,
    pub hard_bin_vocab: Vec<String>,
    pub soft_bin_vocab: Vec<String>,
    pub site_vocab: Vec<String>,
    pub result_segments: Vec<[i64; 2]>,
    pub site_segments: Vec<[i64; 2]>,
    pub uut_segments: Vec<[i64; 2]>,
    pub hard_bin_segments: Vec<[i64; 2]>,
    pub soft_bin_segments: Vec<[i64; 2]>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Header {
    pub version: u32,
    pub n_rows: usize,
    pub n_items: usize,
    pub item_numbers: Vec<i64>,
    pub group_rows: usize,
    pub source: SourceInfo,
    pub columns: Vec<ColumnMeta>,
    pub row_meta: RowMeta,
}

impl Header {
    pub fn column_kind(&self, index: usize) -> Option<&str> {
        self.columns.get(index).map(|c| c.kind.as_str())
    }
}
