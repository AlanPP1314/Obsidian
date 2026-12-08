use thiserror::Error;

#[derive(Debug, Error)]
pub enum IoError {
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
    #[error("CSV error: {0}")]
    Csv(#[from] crate::csv::CsvError),
    #[error("archive error: {0}")]
    Archive(String),
    #[error("unsupported path: {0}")]
    Unsupported(String),
}
