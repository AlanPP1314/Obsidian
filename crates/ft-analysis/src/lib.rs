//! Report parsing, dataset catalog, query handlers and aggregation.

pub mod catalog;
pub mod error;
pub mod model;
pub mod parse;
pub mod query;

pub use catalog::{cache_path_for, DataCatalog};
pub use error::AnalysisError;
pub use model::{Dataset, HeaderInfo, ParsedReport, TestItem};
pub use parse::{detect_format, parse_report, ReportFormat};
pub use query::{
    aggregate_test_item_series, bin_stats, distribution, file_summary, lot_summary_row,
    site_series, test_item_series, yield_trend, QueryEngine,
};

#[cfg(test)]
mod tests {
    use super::*;
    use ft_api::{Filter, ItemId, Query, QueryResult};
    use std::sync::Arc;

    fn sample() -> String {
        [
            "Auto Test Report",
            "Device Name,DUT123",
            "Lot No.,LOT-001",
            "En#,1",
            "Result,UUT,1,2",
            ", ,0,0",
            ", ,10,20",
            "Pass,1,1.5,10",
            "Fail,2,2.5,-",
            "Pass,3,3.5,20",
        ]
        .join("\n")
    }

    fn write_sample(name: &str, body: &str) -> (std::path::PathBuf, std::path::PathBuf) {
        let root = std::env::temp_dir().join(format!(
            "ft-analysis-test-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        std::fs::create_dir_all(&root).unwrap();
        let source = root.join(name);
        std::fs::write(&source, body).unwrap();
        (source, root.join("cache.ftc"))
    }

    #[test]
    fn excludes_site_and_bin_metadata_columns_from_test_items() {
        let body = [
            "Auto Test Report",
            "Device Name,DUT123",
            "Result,UUT,VDD,IDD,Site,HardBin,SoftBin",
            ",,0,0,,,",
            ",,10,20,,,",
            ",,V,uA,,,",
            "Pass,1,1.5,10,D1,AF,9A",
            "Fail,2,2.5,30,D2,AF,9B",
        ]
        .join("\n");
        let (source, cache) = write_sample("meta-cols.csv", &body);
        let catalog = Arc::new(DataCatalog::new());
        let id = catalog.load_file_with_cache(&source, &cache).unwrap();
        let dataset = catalog.get(id).unwrap();

        let names: Vec<_> = dataset.test_items.iter().map(|i| i.name.as_str()).collect();
        assert_eq!(
            names,
            vec!["VDD", "IDD"],
            "Site/HardBin/SoftBin 不应是测试项"
        );
    }

    #[test]
    fn parses_standard_report_and_queries() {
        let root = std::env::temp_dir().join(format!(
            "ft-analysis-test-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        std::fs::create_dir_all(&root).unwrap();
        let source = root.join("sample.csv");
        std::fs::write(&source, sample()).unwrap();
        let cache = root.join("sample.ftc");
        let catalog = Arc::new(DataCatalog::new());
        let id = catalog.load_file_with_cache(&source, &cache).unwrap();
        let dataset = catalog.get(id).unwrap();

        assert_eq!(dataset.test_items.len(), 2);
        assert_eq!(dataset.test_items[0].lower_limit, Some(0.0));
        assert_eq!(dataset.test_items[0].upper_limit, Some(10.0));
        assert_eq!(dataset.header.device_name, "DUT123");
        assert_eq!(dataset.header.lot_no, "LOT-001");

        let engine = QueryEngine::new(catalog.clone());
        let result = engine
            .execute(&Query::TestItemSeries {
                dataset: id,
                item: ItemId(1),
                filter: Filter::All,
            })
            .unwrap();
        let QueryResult::TestItemSeries(series) = result else {
            panic!("wrong result")
        };
        assert_eq!(series.values, vec![Some(1.5), Some(2.5), Some(3.5)]);
        assert_eq!(series.statistics.total_count, 3);
        assert_eq!(series.statistics.mean, Some(2.5));

        let pass_only = engine
            .execute(&Query::TestItemSeries {
                dataset: id,
                item: ItemId(1),
                filter: Filter::PassOnly,
            })
            .unwrap();
        let QueryResult::TestItemSeries(pass_series) = pass_only else {
            panic!("wrong result")
        };
        assert_eq!(pass_series.values, vec![Some(1.5), Some(3.5)]);

        let dist = engine
            .execute(&Query::Distribution {
                dataset: id,
                item: ItemId(2),
                iqr_k: None,
            })
            .unwrap();
        let QueryResult::Distribution(d) = dist else {
            panic!("wrong result")
        };
        assert_eq!(d.values, vec![10.0, 20.0]);
        assert_eq!(d.statistics.total_count, 3);

        let _ = std::fs::remove_dir_all(&root);
    }
}
