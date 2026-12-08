//! Parsed report metadata and dataset records.

use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::Arc;

use ft_domain::{DatasetId, Diagnostic};
use ft_store::ColumnarStore;

#[derive(Clone, Debug, PartialEq)]
pub struct TestItem {
    pub item_number: u32,
    pub name: String,
    pub lower_limit: Option<f64>,
    pub upper_limit: Option<f64>,
    pub unit: Option<String>,
    pub description: Option<String>,
}

impl TestItem {
    pub fn to_dto(&self) -> ft_api::TestItemInfo {
        ft_api::TestItemInfo {
            item_number: self.item_number,
            name: self.name.clone(),
            lower_limit: self.lower_limit,
            upper_limit: self.upper_limit,
            unit: self.unit.clone(),
            description: self.description.clone(),
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct HeaderInfo {
    pub device_name: String,
    pub lot_no: String,
    pub en_number: String,
    pub date: String,
    pub time_start: String,
    pub metadata: BTreeMap<String, String>,
}

pub struct Dataset {
    pub id: DatasetId,
    pub source_path: PathBuf,
    pub name: String,
    pub header: HeaderInfo,
    pub test_items: Vec<TestItem>,
    pub store: Arc<ColumnarStore>,
    pub diagnostics: Vec<Diagnostic>,
}

impl Dataset {
    pub fn n_rows(&self) -> usize {
        self.store.n_rows()
    }

    pub fn item_index(&self, item: u32) -> Option<usize> {
        self.test_items.iter().position(|t| t.item_number == item)
    }

    pub fn item(&self, item: u32) -> Option<&TestItem> {
        self.test_items.iter().find(|t| t.item_number == item)
    }

    pub fn item_numbers(&self) -> Vec<i64> {
        self.store.item_numbers()
    }
}

pub struct ParsedReport {
    pub source_path: PathBuf,
    pub header: HeaderInfo,
    pub test_items: Vec<TestItem>,
    pub store: Arc<ColumnarStore>,
    pub diagnostics: Vec<Diagnostic>,
}
