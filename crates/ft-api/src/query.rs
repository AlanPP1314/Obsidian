//! Query definitions and typed results.

use serde::{Deserialize, Serialize};

use ft_domain::{DatasetId, ItemId};

use crate::commands::{Filter, GroupBy};
use crate::dto::{
    BinStatDto, DistributionDto, FileSummaryDto, LotSummaryDto, SiteSeriesDto, TestItemSeriesDto,
};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Query {
    TestItemSeries {
        dataset: DatasetId,
        item: ItemId,
        filter: Filter,
    },
    FileSummary {
        datasets: Vec<DatasetId>,
    },
    BinStats {
        datasets: Vec<DatasetId>,
    },
    SiteSeries {
        dataset: DatasetId,
        item: Option<ItemId>,
        filter: Filter,
    },
    Distribution {
        dataset: DatasetId,
        item: ItemId,
        iqr_k: Option<f64>,
    },
    YieldTrend {
        dataset: DatasetId,
        item: ItemId,
    },
    YieldTrendMulti {
        datasets: Vec<DatasetId>,
        item: ItemId,
    },
    LotSummary {
        datasets: Vec<DatasetId>,
        group_by: GroupBy,
    },
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum QueryResult {
    TestItemSeries(TestItemSeriesDto),
    FileSummary(Vec<FileSummaryDto>),
    BinStats(Vec<BinStatDto>),
    SiteSeries(SiteSeriesDto),
    Distribution(DistributionDto),
    YieldTrend(Vec<f64>),
    LotSummary(LotSummaryDto),
}
