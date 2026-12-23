//! Stable application-facing contracts.
//!
//! The UI, CLI and Rhai script layer all talk through these types. This keeps
//! three execution paths from drifting and makes script recording a simple
//! serialized command log.

pub mod commands;
pub mod dto;
pub mod job;
pub mod query;

pub use commands::{ChartScope, Command, CommandReceipt, Filter, GroupBy, ScopeMode};
pub use dto::{
    BinStatDto, DistributionDto, FileSummaryDto, LotSummaryDto, LotSummaryRow, ParseOutcomeDto,
    SiteSeriesDto, TestItemInfo, TestItemSeriesDto, WaferDieDto, WaferMapDto,
};
pub use job::{JobEvent, JobId, JobProgress};
pub use query::{Query, QueryResult};

pub use ft_domain::{
    CapabilityStats, ColumnData, ColumnId, ColumnRole, ColumnSchema, ColumnType, DataVersion,
    DatasetId, Diagnostic, DiagnosticSeverity, ItemId, RowId, Schema, SelectionId, SeriesStats,
    SourceKind, SourceMeta, StatValue,
};
