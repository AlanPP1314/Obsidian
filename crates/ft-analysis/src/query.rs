//! Query handlers over parsed datasets.

use std::collections::BTreeMap;
use std::sync::Arc;

use ft_api::{
    BinStatDto, DistributionDto, FileSummaryDto, Filter, GroupBy, ItemId, LotSummaryDto,
    LotSummaryRow, Query, QueryResult, SeriesStats, SiteSeriesDto, TestItemSeriesDto,
};
use ft_domain::{DataVersion, DatasetId, RowId};

use crate::catalog::DataCatalog;
use crate::error::AnalysisError;
use crate::model::Dataset;

pub struct QueryEngine {
    catalog: Arc<DataCatalog>,
}

impl QueryEngine {
    pub fn new(catalog: Arc<DataCatalog>) -> Self {
        Self { catalog }
    }

    pub fn catalog(&self) -> &Arc<DataCatalog> {
        &self.catalog
    }

    pub fn execute(&self, query: &Query) -> Result<QueryResult, AnalysisError> {
        match query {
            Query::TestItemSeries {
                dataset,
                item,
                filter,
            } => {
                let ds = self.dataset(*dataset)?;
                Ok(QueryResult::TestItemSeries(test_item_series(
                    &ds, *item, *filter,
                )?))
            }
            Query::FileSummary { datasets } => {
                let mut out = Vec::new();
                for id in datasets {
                    out.push(file_summary(self.dataset(*id)?.as_ref()));
                }
                Ok(QueryResult::FileSummary(out))
            }
            Query::BinStats { datasets } => {
                let mut out = Vec::new();
                for id in datasets {
                    out.push(bin_stats(self.dataset(*id)?.as_ref()));
                }
                Ok(QueryResult::BinStats(out))
            }
            Query::SiteSeries {
                dataset,
                item,
                filter,
            } => {
                let ds = self.dataset(*dataset)?;
                Ok(QueryResult::SiteSeries(site_series(&ds, *item, *filter)?))
            }
            Query::Distribution {
                dataset,
                item,
                iqr_k,
            } => {
                let ds = self.dataset(*dataset)?;
                Ok(QueryResult::Distribution(distribution(&ds, *item, *iqr_k)?))
            }
            Query::YieldTrend { dataset, item } => {
                let ds = self.dataset(*dataset)?;
                Ok(QueryResult::YieldTrend(yield_trend(&ds, *item)?))
            }
            Query::YieldTrendMulti { datasets, item } => {
                let mut out = Vec::new();
                let mut pass = 0usize;
                let mut total = 0usize;
                for id in datasets {
                    let ds = self.dataset(*id)?;
                    let results = ds.store.row_results()?;
                    for r in results.iter() {
                        total += 1;
                        if r.as_deref().is_some_and(ft_io::value::is_pass_token) {
                            pass += 1;
                        }
                        out.push((pass as f64 / total as f64 * 10000.0).round() / 100.0);
                    }
                }
                let _ = item;
                Ok(QueryResult::YieldTrend(out))
            }
            Query::LotSummary { datasets, group_by } => {
                let mut rows = Vec::new();
                for id in datasets {
                    rows.push(lot_summary_row(self.dataset(*id)?.as_ref()));
                }
                Ok(QueryResult::LotSummary(LotSummaryDto {
                    group_by: *group_by,
                    rows,
                }))
            }
        }
    }

    fn dataset(&self, id: DatasetId) -> Result<Arc<Dataset>, AnalysisError> {
        self.catalog
            .get(id)
            .ok_or(AnalysisError::DatasetNotFound(id.get()))
    }
}

fn filter_mask(dataset: &Dataset, filter: Filter) -> Result<Vec<bool>, AnalysisError> {
    let results = dataset.store.row_results()?;
    let n = results.len();
    let mut keep = vec![true; n];
    match filter {
        Filter::All => {}
        Filter::PassOnly => {
            for (i, r) in results.iter().enumerate() {
                keep[i] = r.as_deref().is_some_and(ft_io::value::is_pass_token);
            }
        }
        Filter::FailOnly => {
            for (i, r) in results.iter().enumerate() {
                keep[i] = r
                    .as_deref()
                    .is_some_and(|v| !ft_io::value::is_pass_token(v));
            }
        }
        Filter::FirstFail => {
            let sites = dataset.store.row_sites()?;
            let mut seen_fail: std::collections::HashSet<i32> = std::collections::HashSet::new();
            for (i, r) in results.iter().enumerate() {
                let site = sites
                    .get(i)
                    .and_then(|s| s.as_deref())
                    .and_then(|s| s.trim().parse::<f64>().ok())
                    .map(|v| v as i32)
                    .unwrap_or(1);
                let is_pass = r.as_deref().is_some_and(ft_io::value::is_pass_token);
                keep[i] = !is_pass && seen_fail.insert(site);
            }
        }
    }
    Ok(keep)
}

pub fn test_item_series(
    dataset: &Dataset,
    item: ItemId,
    filter: Filter,
) -> Result<TestItemSeriesDto, AnalysisError> {
    let index = dataset
        .item_index(item.0)
        .ok_or(AnalysisError::ItemNotFound(item.0))?;
    let item_info = &dataset.test_items[index];
    let values = dataset.store.read_column(index)?.to_f64();
    let results = dataset.store.row_results()?;
    let keep = filter_mask(dataset, filter)?;

    let mut x = Vec::new();
    let mut filtered_values = Vec::new();
    let mut filtered_results = Vec::new();
    let mut groups = Vec::new();
    let mut timestamps = Vec::new();
    for (i, value) in values.iter().enumerate() {
        if !keep.get(i).copied().unwrap_or(false) {
            continue;
        }
        x.push(i as f64);
        filtered_values.push(if value.is_nan() { None } else { Some(*value) });
        filtered_results.push(results.get(i).cloned().flatten().unwrap_or_default());
        groups.push(dataset.name.clone());
        timestamps.push(None);
    }

    let stats = ft_stats::compute_stats_for_values(
        &filtered_values
            .iter()
            .filter_map(|v| *v)
            .collect::<Vec<_>>(),
    );
    // total_count must include missing values, as the original does.
    let stats = SeriesStats {
        total_count: filtered_values.len(),
        ..stats
    };

    Ok(TestItemSeriesDto {
        dataset: dataset.id,
        test_item: item,
        test_name: item_info.name.clone(),
        lower_limit: item_info.lower_limit,
        upper_limit: item_info.upper_limit,
        unit: item_info.unit.clone(),
        x,
        values: filtered_values,
        results: filtered_results,
        groups,
        timestamps,
        statistics: stats,
    })
}

pub fn file_summary(dataset: &Dataset) -> FileSummaryDto {
    let results = dataset.store.row_results().unwrap_or_default();
    let total = results.len();
    let pass = results
        .iter()
        .filter(|r| r.as_deref().is_some_and(ft_io::value::is_pass_token))
        .count();
    FileSummaryDto {
        filename: dataset.name.clone(),
        device_name: dataset.header.device_name.clone(),
        lot_no: dataset.header.lot_no.clone(),
        en_number: dataset.header.en_number.clone(),
        date: dataset.header.date.clone(),
        total_parts: total,
        pass_parts: pass,
        pass_rate: if total > 0 {
            (pass as f64 / total as f64 * 10000.0).round() / 100.0
        } else {
            0.0
        },
        test_items_count: dataset.test_items.len(),
    }
}

pub fn bin_stats(dataset: &Dataset) -> BinStatDto {
    let hard = dataset.store.row_hard_bins().unwrap_or_default();
    let soft = dataset.store.row_soft_bins().unwrap_or_default();
    let mut hard_bin = BTreeMap::new();
    let mut soft_bin = BTreeMap::new();
    for v in hard.iter().flatten() {
        if let Some(bin) = parse_bin(v) {
            *hard_bin.entry(bin).or_insert(0) += 1;
        }
    }
    for v in soft.iter().flatten() {
        if let Some(bin) = parse_bin(v) {
            *soft_bin.entry(bin).or_insert(0) += 1;
        }
    }
    BinStatDto {
        filename: dataset.name.clone(),
        hard_bin,
        soft_bin,
        total_results: hard.len(),
    }
}

fn parse_bin(value: &str) -> Option<i32> {
    value.trim().parse::<f64>().ok().map(|v| v as i32)
}

pub fn site_series(
    dataset: &Dataset,
    item: Option<ItemId>,
    filter: Filter,
) -> Result<SiteSeriesDto, AnalysisError> {
    let item_id = item.unwrap_or(ItemId(1));
    let index = dataset
        .item_index(item_id.0)
        .ok_or(AnalysisError::ItemNotFound(item_id.0))?;
    let info = &dataset.test_items[index];
    let values = dataset.store.read_column(index)?.to_f64();
    let results = dataset.store.row_results()?;
    let sites = dataset.store.row_sites()?;
    let keep = filter_mask(dataset, filter)?;

    let mut site_values: BTreeMap<i32, Vec<f64>> = BTreeMap::new();
    let mut site_results: BTreeMap<i32, Vec<String>> = BTreeMap::new();
    let mut site_rows: BTreeMap<i32, Vec<usize>> = BTreeMap::new();
    for (i, value) in values.iter().enumerate() {
        if !keep.get(i).copied().unwrap_or(false) || value.is_nan() {
            continue;
        }
        let site = sites
            .get(i)
            .and_then(|s| s.as_deref())
            .and_then(|s| s.trim().parse::<f64>().ok())
            .map(|v| v as i32)
            .unwrap_or(1);
        site_values.entry(site).or_default().push(*value);
        site_results
            .entry(site)
            .or_default()
            .push(results.get(i).cloned().flatten().unwrap_or_default());
        site_rows.entry(site).or_default().push(i);
    }

    Ok(SiteSeriesDto {
        dataset: dataset.id,
        test_item: Some(item_id),
        sites: site_values.keys().copied().collect(),
        site_values,
        site_results,
        site_rows,
        lower_limit: info.lower_limit,
        upper_limit: info.upper_limit,
    })
}

pub fn distribution(
    dataset: &Dataset,
    item: ItemId,
    iqr_k: Option<f64>,
) -> Result<DistributionDto, AnalysisError> {
    let index = dataset
        .item_index(item.0)
        .ok_or(AnalysisError::ItemNotFound(item.0))?;
    let info = &dataset.test_items[index];
    let all_values = dataset.store.read_column(index)?.to_f64();
    let results = dataset.store.row_results()?;
    let (values, kept_indices) = if let Some(k) = iqr_k {
        let (v, idx, _) = ft_stats::iqr_filter(&all_values, k);
        (v, idx)
    } else {
        let mut values = Vec::new();
        let mut indices = Vec::new();
        for (i, v) in all_values.iter().enumerate() {
            if v.is_finite() {
                values.push(*v);
                indices.push(i);
            }
        }
        (values, indices)
    };
    let kept_results = kept_indices
        .iter()
        .filter_map(|i| results.get(*i).cloned().flatten())
        .collect::<Vec<_>>();
    let stats = ft_stats::compute_stats_for_values(&values);
    let bin_count = ft_stats::compute_bins(&values, 10, 150);

    Ok(DistributionDto {
        dataset: dataset.id,
        test_item: item,
        test_name: info.name.clone(),
        lower_limit: info.lower_limit,
        upper_limit: info.upper_limit,
        unit: info.unit.clone(),
        values,
        results: kept_results,
        statistics: SeriesStats {
            total_count: all_values.len(),
            ..stats
        },
        bin_count,
    })
}

pub fn yield_trend(dataset: &Dataset, _item: ItemId) -> Result<Vec<f64>, AnalysisError> {
    let results = dataset.store.row_results()?;
    let mut pass = 0usize;
    let mut out = Vec::with_capacity(results.len());
    for (i, r) in results.iter().enumerate() {
        if r.as_deref().is_some_and(ft_io::value::is_pass_token) {
            pass += 1;
        }
        out.push((pass as f64 / (i + 1) as f64 * 10000.0).round() / 100.0);
    }
    Ok(out)
}

pub fn lot_summary_row(dataset: &Dataset) -> LotSummaryRow {
    let summary = file_summary(dataset);
    let bins = bin_stats(dataset);
    LotSummaryRow {
        filename: summary.filename,
        lot_no: summary.lot_no,
        device_name: summary.device_name,
        date: summary.date,
        total_parts: summary.total_parts,
        pass_parts: summary.pass_parts,
        fail_parts: summary.total_parts.saturating_sub(summary.pass_parts),
        yield_rate: summary.pass_rate,
        hard_bin: bins.hard_bin,
        soft_bin: bins.soft_bin,
    }
}

/// Multi-dataset series used by the main chart and the CLI aggregation path.
pub fn aggregate_test_item_series(
    datasets: &[Arc<Dataset>],
    item: ItemId,
    group_by: GroupBy,
    filter: Filter,
) -> Result<TestItemSeriesDto, AnalysisError> {
    let mut combined = TestItemSeriesDto {
        dataset: datasets.first().map(|d| d.id).unwrap_or(DatasetId(0)),
        test_item: item,
        test_name: String::new(),
        lower_limit: None,
        upper_limit: None,
        unit: None,
        x: Vec::new(),
        values: Vec::new(),
        results: Vec::new(),
        groups: Vec::new(),
        timestamps: Vec::new(),
        statistics: SeriesStats::empty(0),
    };
    let mut offset = 0.0f64;
    let mut all_values = Vec::new();
    for dataset in datasets {
        let series = test_item_series(dataset, item, filter)?;
        if combined.test_name.is_empty() {
            combined.test_name = series.test_name.clone();
            combined.lower_limit = series.lower_limit;
            combined.upper_limit = series.upper_limit;
            combined.unit = series.unit.clone();
        }
        combined.x.extend(series.x.iter().map(|x| x + offset));
        let values = series.values;
        all_values.extend(values.iter().filter_map(|v| *v));
        combined.values.extend(values);
        combined.results.extend(series.results);
        combined.timestamps.extend(series.timestamps);
        let label = match group_by {
            GroupBy::Filename => dataset.name.clone(),
            GroupBy::LotNo => dataset.header.lot_no.clone(),
            GroupBy::Site => dataset.header.en_number.clone(),
            GroupBy::Tester => dataset
                .header
                .metadata
                .get("tester")
                .cloned()
                .unwrap_or_default(),
        };
        combined
            .groups
            .extend(std::iter::repeat_n(label, series.x.len()));
        offset += series.x.len() as f64;
    }
    combined.statistics = ft_stats::compute_stats_for_values(&all_values);
    combined.statistics.total_count = combined.values.len();
    Ok(combined)
}

/// Stable row identity for linked brushing.
pub fn row_id(dataset: DatasetId, row: usize) -> RowId {
    RowId::new(dataset, row as u32)
}

pub fn dataset_version(_dataset: &Dataset) -> DataVersion {
    DataVersion(1)
}
