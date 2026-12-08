//! Column-oriented data containers shared by parsing, storage and analysis.

use crate::schema::ColumnType;

#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[derive(Clone, Debug, PartialEq)]
pub enum CellValue {
    Null,
    Int(i64),
    Number(f64),
    Bool(bool),
    Text(String),
}

impl CellValue {
    pub fn as_f64(&self) -> f64 {
        match self {
            Self::Int(v) => *v as f64,
            Self::Number(v) => *v,
            Self::Bool(v) => {
                if *v {
                    1.0
                } else {
                    0.0
                }
            }
            Self::Null | Self::Text(_) => f64::NAN,
        }
    }

    pub fn as_text(&self) -> Option<&str> {
        match self {
            Self::Text(v) => Some(v),
            _ => None,
        }
    }

    pub fn is_null(&self) -> bool {
        matches!(self, Self::Null)
    }
}

/// A typed column. Missing numeric values are represented as `NaN` in `F64`;
/// nullable integer/bool/string columns use `Option`.
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[derive(Clone, Debug, PartialEq)]
pub enum ColumnData {
    I16(Vec<Option<i16>>),
    I32(Vec<Option<i32>>),
    I64(Vec<Option<i64>>),
    F64(Vec<f64>),
    Bool(Vec<Option<bool>>),
    Str(Vec<Option<String>>),
    Mixed(Vec<CellValue>),
    Null(usize),
}

impl ColumnData {
    pub fn len(&self) -> usize {
        match self {
            Self::I16(v) => v.len(),
            Self::I32(v) => v.len(),
            Self::I64(v) => v.len(),
            Self::F64(v) => v.len(),
            Self::Bool(v) => v.len(),
            Self::Str(v) => v.len(),
            Self::Mixed(v) => v.len(),
            Self::Null(n) => *n,
        }
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    pub fn data_type(&self) -> ColumnType {
        match self {
            Self::I16(_) => ColumnType::I16,
            Self::I32(_) => ColumnType::I32,
            Self::I64(_) => ColumnType::I64,
            Self::F64(_) => ColumnType::F64,
            Self::Bool(_) => ColumnType::Bool,
            Self::Str(_) => ColumnType::String,
            Self::Mixed(_) => ColumnType::Mixed,
            Self::Null(_) => ColumnType::Null,
        }
    }

    pub fn null_count(&self) -> usize {
        match self {
            Self::I16(v) => v.iter().filter(|x| x.is_none()).count(),
            Self::I32(v) => v.iter().filter(|x| x.is_none()).count(),
            Self::I64(v) => v.iter().filter(|x| x.is_none()).count(),
            Self::F64(v) => v.iter().filter(|x| x.is_nan()).count(),
            Self::Bool(v) => v.iter().filter(|x| x.is_none()).count(),
            Self::Str(v) => v.iter().filter(|x| x.is_none()).count(),
            Self::Mixed(v) => v.iter().filter(|x| x.is_null()).count(),
            Self::Null(n) => *n,
        }
    }

    /// Convert to a float64 view; missing/non-numeric values become `NaN`.
    /// This is the bridge used by the numpy-compatible statistics kernel.
    pub fn to_f64(&self) -> Vec<f64> {
        match self {
            Self::I16(v) => v
                .iter()
                .map(|x| x.map(f64::from).unwrap_or(f64::NAN))
                .collect(),
            Self::I32(v) => v
                .iter()
                .map(|x| x.map(f64::from).unwrap_or(f64::NAN))
                .collect(),
            Self::I64(v) => v
                .iter()
                .map(|x| x.map(|n| n as f64).unwrap_or(f64::NAN))
                .collect(),
            Self::F64(v) => v.clone(),
            Self::Bool(v) => v
                .iter()
                .map(|x| x.map(|b| if b { 1.0 } else { 0.0 }).unwrap_or(f64::NAN))
                .collect(),
            Self::Str(v) => v.iter().map(|_| f64::NAN).collect(),
            Self::Mixed(v) => v.iter().map(CellValue::as_f64).collect(),
            Self::Null(n) => vec![f64::NAN; *n],
        }
    }

    pub fn from_f64(values: Vec<f64>) -> Self {
        Self::F64(values)
    }

    pub fn is_numeric(&self) -> bool {
        matches!(
            self,
            Self::I16(_) | Self::I32(_) | Self::I64(_) | Self::F64(_) | Self::Bool(_)
        )
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RowRange {
    pub start: usize,
    pub end: usize,
}

impl RowRange {
    pub const fn new(start: usize, end: usize) -> Self {
        Self { start, end }
    }

    pub const fn all(n_rows: usize) -> Self {
        Self {
            start: 0,
            end: n_rows,
        }
    }

    pub fn is_empty(&self) -> bool {
        self.end <= self.start
    }
}

/// A projected batch returned by a table scan. Keeping a dedicated type makes
/// it possible to add dictionary/Arrow-backed batches later without changing
/// callers.
#[derive(Clone, Debug)]
pub struct TableBatch {
    pub columns: Vec<ColumnData>,
    pub n_rows: usize,
}

/// In-memory table used by tests, scripts and small datasets.
#[derive(Clone, Debug)]
pub struct Table {
    pub schema: std::sync::Arc<crate::schema::Schema>,
    pub columns: Vec<ColumnData>,
    pub n_rows: usize,
}

impl Table {
    pub fn new(schema: std::sync::Arc<crate::schema::Schema>, columns: Vec<ColumnData>) -> Self {
        let n_rows = columns.first().map(ColumnData::len).unwrap_or(0);
        Self {
            schema,
            columns,
            n_rows,
        }
    }

    pub fn column(&self, id: crate::ids::ColumnId) -> Option<&ColumnData> {
        self.columns.get(id.0)
    }
}
