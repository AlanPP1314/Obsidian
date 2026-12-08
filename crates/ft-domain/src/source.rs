//! Source file metadata independent of the storage backend.

#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SourceKind {
    LocalFile,
    LocalFolder,
    Ftp,
    Archive,
    Unknown,
}

#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[derive(Clone, Debug, PartialEq)]
pub struct SourceMeta {
    pub path: String,
    pub name: String,
    pub size: u64,
    /// Unix epoch milliseconds. Stored separately from the platform-specific
    /// `SystemTime` so it can be serialized and compared without loss.
    pub modified_ms: Option<u64>,
    pub kind: SourceKind,
}

impl SourceMeta {
    pub fn local(path: impl Into<String>, name: impl Into<String>, size: u64) -> Self {
        Self {
            path: path.into(),
            name: name.into(),
            size,
            modified_ms: None,
            kind: SourceKind::LocalFile,
        }
    }
}
