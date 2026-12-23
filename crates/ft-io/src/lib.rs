//! Input utilities preserving the original parser's text semantics.

pub mod csv;
pub mod encoding;
pub mod error;
pub mod fs;
pub mod imports;
pub mod sha1;
pub mod temp;
pub mod value;
pub mod zip_extract;

pub use csv::{parse_csv, parse_csv_bytes, CsvError};
pub use encoding::{decode_auto, decode_ignore, DecodedText};
pub use error::IoError;
pub use fs::{deduplicate_files, discover_local, glob_match, is_tnr_bin, FileEntry};
pub use sha1::sha1_hex;
pub use value::{classify_cell, legacy_numeric_value, parse_measurement, CellKind, ParsedCell};
pub use zip_extract::extract_zip_csv;
