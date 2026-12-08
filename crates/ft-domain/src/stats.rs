//! Numeric result types with explicit non-finite semantics.

#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub enum StatValue {
    #[default]
    Undefined,
    Finite(f64),
    PosInf,
    NegInf,
    NaN,
}

impl StatValue {
    pub fn from_f64(value: f64) -> Self {
        if value.is_nan() {
            Self::NaN
        } else if value == f64::INFINITY {
            Self::PosInf
        } else if value == f64::NEG_INFINITY {
            Self::NegInf
        } else {
            Self::Finite(value)
        }
    }

    pub fn as_f64(self) -> f64 {
        match self {
            Self::Finite(v) => v,
            Self::PosInf => f64::INFINITY,
            Self::NegInf => f64::NEG_INFINITY,
            Self::NaN | Self::Undefined => f64::NAN,
        }
    }

    pub fn is_defined(self) -> bool {
        !matches!(self, Self::NaN | Self::Undefined)
    }

    pub fn is_finite(self) -> bool {
        matches!(self, Self::Finite(_))
    }
}

#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SeriesStats {
    pub mean: Option<f64>,
    pub std: Option<f64>,
    pub total_count: usize,
}

impl SeriesStats {
    pub const fn empty(total_count: usize) -> Self {
        Self {
            mean: None,
            std: None,
            total_count,
        }
    }
}

#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CapabilityStats {
    pub cp: StatValue,
    pub cpk: Option<f64>,
    pub cpu: Option<f64>,
    pub cpl: Option<f64>,
    pub out_of_spec_count: Option<usize>,
}
