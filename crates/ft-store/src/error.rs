use thiserror::Error;

#[derive(Debug, Error)]
pub enum StorageError {
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
    #[error("JSON error: {0}")]
    Json(#[from] serde_json::Error),
    #[error("cache format mismatch (magic)")]
    InvalidMagic,
    #[error("unsupported cache version: {0}")]
    UnsupportedVersion(u32),
    #[error("source file changed; cache invalid")]
    SourceChanged,
    #[error("corrupt cache: {0}")]
    Corrupt(String),
    #[error("codec error: {0}")]
    Codec(String),
}
