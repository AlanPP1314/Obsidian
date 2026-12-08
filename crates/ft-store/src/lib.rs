//! FTCOL v2 columnar cache and the `TableReader` port.

pub mod cache;
pub mod codec;
pub mod error;
pub mod header;

pub use cache::{default_cache_dir, default_cache_path, source_fingerprint};
pub use codec::{build_store, BuildRequest, ColumnarStore, RowInput, TableReader};
pub use error::StorageError;
pub use header::{
    ColumnMeta, Header, RowMeta, Segment, DEFAULT_GROUP_BYTES, FORMAT_VERSION, MAGIC, MAGIC_LEN,
};

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    fn temp_root() -> PathBuf {
        let root = std::env::temp_dir().join(format!(
            "ft-store-test-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        std::fs::create_dir_all(&root).unwrap();
        root
    }

    #[test]
    fn roundtrip_preserves_values_and_row_meta() {
        let root = temp_root();
        let source = root.join("sample.csv");
        std::fs::write(&source, "Result,UUT,1,2\nPass,1,1.25,10\nFail,2,2.50,-\n").unwrap();
        let cache = root.join("sample.ftc");
        let rows = vec![
            RowInput {
                values: vec![Some("1.25".into()), Some("10".into())],
                result: Some("Pass".into()),
                uut: Some("1".into()),
                site: Some("1".into()),
                hard_bin: Some("1".into()),
                soft_bin: Some("1".into()),
            },
            RowInput {
                values: vec![Some("2.50".into()), Some("-".into())],
                result: Some("Fail".into()),
                uut: Some("2".into()),
                site: Some("2".into()),
                hard_bin: Some("2".into()),
                soft_bin: Some("2".into()),
            },
        ];
        let request = BuildRequest::new(&cache, &source, &[1, 2], &rows);
        let store = build_store(&request).expect("build");
        assert_eq!(store.n_rows(), 2);
        assert_eq!(store.n_items(), 2);
        assert_eq!(store.item_numbers(), vec![1, 2]);

        let c0 = store.read_column(0).unwrap();
        assert_eq!(c0.to_f64(), vec![1.25, 2.5]);
        let c1 = store.read_column(1).unwrap();
        let v1 = c1.to_f64();
        assert_eq!(v1[0], 10.0);
        assert!(v1[1].is_nan());
        assert_eq!(
            store.row_results().unwrap(),
            vec![Some("Pass".into()), Some("Fail".into())]
        );
        assert_eq!(
            store.row_sites().unwrap(),
            vec![Some("1".into()), Some("2".into())]
        );
        assert_eq!(store.row_uuts().unwrap(), vec![Some(1), Some(2)]);

        let stats = store.column_stats(0).unwrap();
        assert_eq!(stats.mean, Some(1.875));
        assert_eq!(stats.total_count, 2);

        // Reopening with the same source validates size/mtime.
        let reopened = ColumnarStore::open(&cache, Some(&source)).unwrap();
        assert_eq!(reopened.n_rows(), 2);
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn source_change_invalidates_cache() {
        let root = temp_root();
        let source = root.join("sample.csv");
        std::fs::write(&source, "a,b,c\n").unwrap();
        let cache = root.join("sample.ftc");
        let rows = vec![RowInput::default()];
        let store = build_store(&BuildRequest::new(&cache, &source, &[1], &rows)).unwrap();
        assert_eq!(store.n_rows(), 1);
        std::thread::sleep(std::time::Duration::from_millis(10));
        std::fs::write(&source, "a,b,c\nmore\n").unwrap();
        assert!(matches!(
            ColumnarStore::open(&cache, Some(&source)),
            Err(StorageError::SourceChanged)
        ));
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn header_magic_is_exact() {
        assert_eq!(MAGIC, b"FTCOL\x01\x00\x00");
        assert_eq!(FORMAT_VERSION, 2);
    }
}
