//! Analysis errors.

use thiserror::Error;

#[derive(Debug, Error)]
pub enum AnalysisError {
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
    #[error("CSV error: {0}")]
    Csv(#[from] ft_io::CsvError),
    #[error("storage error: {0}")]
    Storage(#[from] ft_store::StorageError),
    #[error("wafer error: {0}")]
    Wafer(#[from] ft_wafer::WaferError),
    #[error("parse error: {0}")]
    Parse(String),
    #[error("query error: {0}")]
    Query(String),
    #[error("dataset not found: {0}")]
    DatasetNotFound(u64),
    #[error("test item not found: {0}")]
    ItemNotFound(u32),
}
