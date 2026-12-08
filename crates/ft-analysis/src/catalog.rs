//! Dataset catalog: stable IDs and lifecycle for parsed reports.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};

use ft_domain::DatasetId;

use crate::error::AnalysisError;
use crate::model::{Dataset, ParsedReport};
use crate::parse::{parse_report, source_cache_path};

#[derive(Default)]
pub struct DataCatalog {
    next_id: AtomicU64,
    datasets: Mutex<HashMap<u64, Arc<Dataset>>>,
}

impl DataCatalog {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn load_file(&self, path: impl AsRef<Path>) -> Result<DatasetId, AnalysisError> {
        let path = path.as_ref();
        let cache = source_cache_path(path);
        self.load_file_with_cache(path, cache)
    }

    pub fn load_file_with_cache(
        &self,
        path: impl AsRef<Path>,
        cache_path: impl AsRef<Path>,
    ) -> Result<DatasetId, AnalysisError> {
        let parsed = parse_report(path, cache_path)?;
        let id = DatasetId(self.next_id.fetch_add(1, Ordering::Relaxed) + 1);
        let dataset = Arc::new(dataset_from_parsed(id, parsed));
        self.datasets
            .lock()
            .map_err(|_| AnalysisError::Query("catalog lock poisoned".into()))?
            .insert(id.get(), dataset);
        Ok(id)
    }

    pub fn get(&self, id: DatasetId) -> Option<Arc<Dataset>> {
        self.datasets
            .lock()
            .ok()
            .and_then(|map| map.get(&id.get()).cloned())
    }

    pub fn list(&self) -> Vec<DatasetId> {
        self.datasets
            .lock()
            .map(|map| {
                let mut ids: Vec<_> = map.keys().copied().map(DatasetId).collect();
                ids.sort();
                ids
            })
            .unwrap_or_default()
    }

    pub fn clear(&self) {
        if let Ok(mut map) = self.datasets.lock() {
            map.clear();
        }
    }

    pub fn remove(&self, id: DatasetId) -> Option<Arc<Dataset>> {
        self.datasets.lock().ok()?.remove(&id.get())
    }
}

fn dataset_from_parsed(id: DatasetId, parsed: ParsedReport) -> Dataset {
    let name = parsed
        .source_path
        .file_name()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_else(|| parsed.source_path.to_string_lossy().into_owned());
    Dataset {
        id,
        source_path: parsed.source_path.clone(),
        name,
        header: parsed.header,
        test_items: parsed.test_items,
        store: parsed.store,
        diagnostics: parsed.diagnostics,
    }
}

pub fn cache_path_for(path: impl AsRef<Path>) -> PathBuf {
    source_cache_path(path)
}
