//! Dataset schema: typed columns with stable roles.

use crate::ids::ColumnId;

#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ColumnRole {
    Measurement,
    LowerLimit,
    UpperLimit,
    Site,
    HardBin,
    SoftBin,
    Result,
    Uut,
    Timestamp,
    Meta,
    Other,
}

impl ColumnRole {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Measurement => "measurement",
            Self::LowerLimit => "lower_limit",
            Self::UpperLimit => "upper_limit",
            Self::Site => "site",
            Self::HardBin => "hard_bin",
            Self::SoftBin => "soft_bin",
            Self::Result => "result",
            Self::Uut => "uut",
            Self::Timestamp => "timestamp",
            Self::Meta => "meta",
            Self::Other => "other",
        }
    }
}

#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ColumnType {
    I16,
    I32,
    I64,
    F64,
    Bool,
    String,
    Mixed,
    Null,
}

impl ColumnType {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::I16 => "i16",
            Self::I32 => "i32",
            Self::I64 => "i64",
            Self::F64 => "f64",
            Self::Bool => "bool",
            Self::String => "string",
            Self::Mixed => "mixed",
            Self::Null => "null",
        }
    }
}

#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[derive(Clone, Debug, PartialEq)]
pub struct ColumnSchema {
    pub name: String,
    pub role: ColumnRole,
    pub data_type: ColumnType,
    pub unit: Option<String>,
}

impl ColumnSchema {
    pub fn new(name: impl Into<String>, role: ColumnRole, data_type: ColumnType) -> Self {
        Self {
            name: name.into(),
            role,
            data_type,
            unit: None,
        }
    }

    pub fn with_unit(mut self, unit: impl Into<String>) -> Self {
        self.unit = Some(unit.into());
        self
    }
}

#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[derive(Clone, Debug, PartialEq)]
pub struct Schema {
    pub columns: Vec<ColumnSchema>,
    pub version: u32,
}

impl Schema {
    pub fn new(columns: Vec<ColumnSchema>, version: u32) -> Self {
        Self { columns, version }
    }

    pub fn empty() -> Self {
        Self {
            columns: Vec::new(),
            version: 1,
        }
    }

    pub fn len(&self) -> usize {
        self.columns.len()
    }

    pub fn is_empty(&self) -> bool {
        self.columns.is_empty()
    }

    pub fn column(&self, id: ColumnId) -> Option<&ColumnSchema> {
        self.columns.get(id.0)
    }

    pub fn index_of(&self, name: &str) -> Option<usize> {
        self.columns
            .iter()
            .position(|c| c.name.eq_ignore_ascii_case(name))
    }
}
