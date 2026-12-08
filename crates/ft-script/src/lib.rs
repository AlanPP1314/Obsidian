//! Rhai-based scripting facade over the stable analysis API.
//!
//! Scripts never touch internal parsers or `.ftc` structs. They call the same
//! catalog/query functions as the UI and CLI, and are subject to operation,
//! call-depth and optional path-root limits.

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use ft_analysis::{DataCatalog, QueryEngine};
use ft_api::{Filter, ItemId, Query};
use rhai::{Array, Dynamic, Engine, EvalAltResult, Map, Position};
use thiserror::Error;

#[derive(Clone, Debug)]
pub struct ScriptLimits {
    pub max_operations: u64,
    pub max_call_levels: usize,
    pub max_string_size: usize,
    pub allowed_root: Option<PathBuf>,
}

impl Default for ScriptLimits {
    fn default() -> Self {
        Self {
            max_operations: 2_000_000,
            max_call_levels: 64,
            max_string_size: 1_000_000,
            allowed_root: None,
        }
    }
}

#[derive(Debug, Error)]
pub enum ScriptError {
    #[error("script parse/eval error: {0}")]
    Eval(String),
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
    #[error("analysis error: {0}")]
    Analysis(#[from] ft_analysis::AnalysisError),
}

#[derive(Clone, Debug, PartialEq)]
pub enum RecordedCommand {
    LoadFiles(Vec<String>),
    Series { dataset: u64, item: u32 },
    Distribution { dataset: u64, item: u32 },
}

pub struct ScriptEngine {
    catalog: Arc<DataCatalog>,
    queries: Arc<QueryEngine>,
    limits: ScriptLimits,
    recorded: Mutex<Vec<RecordedCommand>>,
}

impl ScriptEngine {
    pub fn new(catalog: Arc<DataCatalog>, limits: ScriptLimits) -> Self {
        let queries = Arc::new(QueryEngine::new(catalog.clone()));
        Self {
            catalog,
            queries,
            limits,
            recorded: Mutex::new(Vec::new()),
        }
    }

    pub fn recorded(&self) -> Vec<RecordedCommand> {
        self.recorded.lock().map(|v| v.clone()).unwrap_or_default()
    }

    pub fn run(&self, source: &str) -> Result<String, ScriptError> {
        let mut engine = Engine::new();
        engine.set_max_operations(self.limits.max_operations);
        engine.set_max_call_levels(self.limits.max_call_levels);
        engine.set_max_string_size(self.limits.max_string_size);

        let catalog = self.catalog.clone();
        let queries = self.queries.clone();
        let recorded = Arc::new(Mutex::new(Vec::new()));
        let root = self.limits.allowed_root.clone();

        let catalog_load = catalog.clone();
        let recorded_load = recorded.clone();
        let root_load = root.clone();
        engine.register_fn(
            "load_files",
            move |paths: Array| -> Result<Array, Box<EvalAltResult>> {
                let mut out = Array::new();
                let mut loaded = Vec::new();
                for value in paths {
                    let Some(path) = value.into_string().ok() else {
                        return Err(runtime("load_files expects strings"));
                    };
                    if let Some(root) = &root_load {
                        let absolute = std::path::absolute(Path::new(&path))
                            .unwrap_or_else(|_| PathBuf::from(&path));
                        if !absolute.starts_with(root) {
                            return Err(runtime("path is outside the allowed root"));
                        }
                    }
                    let id = catalog_load
                        .load_file(&path)
                        .map_err(|e| runtime(&e.to_string()))?;
                    out.push(Dynamic::from(id.get() as i64));
                    loaded.push(path);
                }
                if let Ok(mut log) = recorded_load.lock() {
                    log.push(RecordedCommand::LoadFiles(loaded));
                }
                Ok(out)
            },
        );

        let catalog_count = catalog.clone();
        engine.register_fn("dataset_count", move || -> i64 {
            catalog_count.list().len() as i64
        });

        let catalog_items = catalog.clone();
        engine.register_fn(
            "test_items",
            move |dataset: i64| -> Result<Array, Box<EvalAltResult>> {
                let Some(ds) = catalog_items.get(ft_domain::DatasetId(dataset as u64)) else {
                    return Err(runtime("dataset not found"));
                };
                let mut out = Array::new();
                for item in &ds.test_items {
                    let mut map = Map::new();
                    map.insert("item_number".into(), Dynamic::from(item.item_number as i64));
                    map.insert("name".into(), Dynamic::from(item.name.clone()));
                    map.insert(
                        "lower_limit".into(),
                        Dynamic::from(item.lower_limit.unwrap_or(f64::NAN)),
                    );
                    map.insert(
                        "upper_limit".into(),
                        Dynamic::from(item.upper_limit.unwrap_or(f64::NAN)),
                    );
                    out.push(Dynamic::from_map(map));
                }
                Ok(out)
            },
        );

        let query_series = queries.clone();
        let recorded_series = recorded.clone();
        engine.register_fn(
            "series",
            move |dataset: i64, item: i64| -> Result<Map, Box<EvalAltResult>> {
                let q = Query::TestItemSeries {
                    dataset: ft_domain::DatasetId(dataset as u64),
                    item: ItemId(item as u32),
                    filter: Filter::All,
                };
                let result = query_series
                    .execute(&q)
                    .map_err(|e| runtime(&e.to_string()))?;
                if let Ok(mut log) = recorded_series.lock() {
                    log.push(RecordedCommand::Series {
                        dataset: dataset as u64,
                        item: item as u32,
                    });
                }
                Ok(series_to_map(result))
            },
        );

        let query_dist = queries.clone();
        let recorded_dist = recorded.clone();
        engine.register_fn(
            "distribution",
            move |dataset: i64, item: i64| -> Result<Map, Box<EvalAltResult>> {
                let q = Query::Distribution {
                    dataset: ft_domain::DatasetId(dataset as u64),
                    item: ItemId(item as u32),
                    iqr_k: None,
                };
                let result = query_dist
                    .execute(&q)
                    .map_err(|e| runtime(&e.to_string()))?;
                if let Ok(mut log) = recorded_dist.lock() {
                    log.push(RecordedCommand::Distribution {
                        dataset: dataset as u64,
                        item: item as u32,
                    });
                }
                Ok(result_to_map(result))
            },
        );

        let result = engine
            .eval::<Dynamic>(source)
            .map_err(|e| ScriptError::Eval(e.to_string()))?;
        let mut all = self.recorded.lock().map(|v| v.clone()).unwrap_or_default();
        if let Ok(log) = recorded.lock() {
            all.extend(log.iter().cloned());
        }
        if let Ok(mut target) = self.recorded.lock() {
            *target = all;
        }
        Ok(result.to_string())
    }
}

fn runtime(message: &str) -> Box<EvalAltResult> {
    Box::new(EvalAltResult::ErrorRuntime(
        message.to_string().into(),
        Position::NONE,
    ))
}

fn series_to_map(result: ft_api::QueryResult) -> Map {
    let ft_api::QueryResult::TestItemSeries(series) = result else {
        return Map::new();
    };
    let mut map = Map::new();
    map.insert("test_name".into(), Dynamic::from(series.test_name));
    map.insert("test_item".into(), Dynamic::from(series.test_item.0 as i64));
    map.insert(
        "mean".into(),
        Dynamic::from(series.statistics.mean.unwrap_or(f64::NAN)),
    );
    map.insert(
        "std".into(),
        Dynamic::from(series.statistics.std.unwrap_or(f64::NAN)),
    );
    map.insert(
        "total_count".into(),
        Dynamic::from(series.statistics.total_count as i64),
    );
    let values: Array = series
        .values
        .into_iter()
        .map(|v| Dynamic::from(v.unwrap_or(f64::NAN)))
        .collect();
    map.insert("values".into(), Dynamic::from(values));
    map
}

fn result_to_map(result: ft_api::QueryResult) -> Map {
    match result {
        ft_api::QueryResult::Distribution(d) => {
            let mut map = Map::new();
            map.insert("test_name".into(), Dynamic::from(d.test_name));
            map.insert("bin_count".into(), Dynamic::from(d.bin_count as i64));
            map.insert(
                "mean".into(),
                Dynamic::from(d.statistics.mean.unwrap_or(f64::NAN)),
            );
            map.insert(
                "std".into(),
                Dynamic::from(d.statistics.std.unwrap_or(f64::NAN)),
            );
            let values: Array = d.values.into_iter().map(Dynamic::from).collect();
            map.insert("values".into(), Dynamic::from(values));
            map
        }
        other => series_to_map(other),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn script_can_load_and_query() {
        let catalog = Arc::new(DataCatalog::new());
        let dir = std::env::temp_dir().join(format!("ft-script-test-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let file = dir.join("s.csv");
        std::fs::write(
            &file,
            "Auto Test Report\nResult,UUT,1\n, ,0\n, ,10\nPass,1,1.5\nFail,2,2.5\n",
        )
        .unwrap();
        let engine = ScriptEngine::new(catalog, ScriptLimits::default());
        let script = format!(
            r#"
            let ids = load_files(["{}"]);
            let items = test_items(ids[0]);
            let s = series(ids[0], 1);
            s.test_name
            "#,
            file.to_string_lossy().replace('\\', "/")
        );
        let out = engine.run(&script).unwrap();
        assert!(out.contains("1"));
        let _ = std::fs::remove_dir_all(&dir);
    }
}
