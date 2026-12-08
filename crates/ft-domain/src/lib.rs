//! Pure domain types for the FT data analysis system.
//!
//! This crate intentionally has no I/O, UI, async-runtime or serialization
//! dependency by default. Enable the `serde` feature only at protocol or
//! persistence boundaries.

pub mod column;
pub mod diagnostic;
pub mod ids;
pub mod schema;
pub mod selection;
pub mod source;
pub mod stats;

pub use column::{CellValue, ColumnData, RowRange, Table, TableBatch};
pub use diagnostic::{Diagnostic, DiagnosticSeverity};
pub use ids::{ColumnId, DataVersion, DatasetId, ItemId, RowId, SelectionId};
pub use schema::{ColumnRole, ColumnSchema, ColumnType, Schema};
pub use selection::{RowSet, Selection, SelectionExpr};
pub use source::{SourceKind, SourceMeta};
pub use stats::{CapabilityStats, SeriesStats, StatValue};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn row_set_tracks_membership_and_count() {
        let mut set = RowSet::new(130);
        set.insert(0);
        set.insert(64);
        set.insert(129);
        assert!(set.contains(0));
        assert!(set.contains(64));
        assert!(set.contains(129));
        assert!(!set.contains(1));
        assert_eq!(set.count(), 3);
        assert_eq!(set.iter_indices().collect::<Vec<_>>(), vec![0, 64, 129]);
    }

    #[test]
    fn column_data_converts_to_f64_with_nan_for_nulls() {
        let col = ColumnData::I32(vec![Some(1), None, Some(-3)]);
        let values = col.to_f64();
        assert_eq!(values[0], 1.0);
        assert!(values[1].is_nan());
        assert_eq!(values[2], -3.0);
    }
}
