//! Renderer-independent chart specification.
//!
//! The UI and exporters consume the same `ChartSpec`; adding a chart type is a
//! new mark/renderer branch rather than a new UI-specific code path.

use std::collections::BTreeMap;

use ft_domain::{DatasetId, SelectionId};

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Mark {
    Scatter,
    Line,
    Bar,
    Histogram,
    Wafer,
}

#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Encoding {
    pub x: Option<String>,
    pub y: Option<String>,
    pub color: Option<String>,
    pub size: Option<String>,
    pub facet: Option<String>,
}

impl Default for Encoding {
    fn default() -> Self {
        Self {
            x: Some("x".into()),
            y: Some("value".into()),
            color: Some("result".into()),
            size: None,
            facet: None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Scale {
    Linear,
    Log,
    Category,
    Time,
}

#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Facet {
    pub column: String,
    pub columns: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AnnotationKind {
    LowerLimit,
    UpperLimit,
    Mean,
    ThreeSigma,
    Custom,
}

#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Annotation {
    pub kind: AnnotationKind,
    pub label: String,
    pub value: f64,
    pub color: String,
}

#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct DataRef {
    pub dataset: DatasetId,
    pub query: Option<String>,
}

#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ChartSpec {
    pub title: String,
    pub mark: Mark,
    pub encoding: Encoding,
    pub data: DataRef,
    pub scales: Vec<Scale>,
    pub facet: Option<Facet>,
    pub annotations: Vec<Annotation>,
    pub selection: SelectionId,
}

impl ChartSpec {
    pub fn scatter(dataset: DatasetId, selection: SelectionId) -> Self {
        Self {
            title: "Test Item Distribution".into(),
            mark: Mark::Scatter,
            encoding: Encoding::default(),
            data: DataRef {
                dataset,
                query: None,
            },
            scales: vec![Scale::Linear, Scale::Linear],
            facet: None,
            annotations: Vec::new(),
            selection,
        }
    }
}

#[derive(Clone, Debug, Default)]
pub struct DataView {
    pub n_rows: usize,
    pub columns: BTreeMap<String, Vec<f64>>,
    pub labels: BTreeMap<String, Vec<String>>,
}

impl DataView {
    pub fn numeric(&self, name: &str) -> Option<&[f64]> {
        self.columns.get(name).map(Vec::as_slice)
    }

    pub fn label(&self, name: &str) -> Option<&[String]> {
        self.labels.get(name).map(Vec::as_slice)
    }
}

#[derive(Debug, thiserror::Error)]
pub enum VizError {
    #[error("unsupported mark: {0:?}")]
    UnsupportedMark(Mark),
    #[error("renderer error: {0}")]
    Renderer(String),
}

pub trait ChartRenderer {
    fn render(&mut self, spec: &ChartSpec, view: &DataView) -> Result<(), VizError>;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scatter_spec_is_well_formed() {
        let spec = ChartSpec::scatter(DatasetId(1), SelectionId(2));
        assert_eq!(spec.mark, Mark::Scatter);
        assert_eq!(spec.encoding.x.as_deref(), Some("x"));
        assert_eq!(spec.scales.len(), 2);
    }
}
