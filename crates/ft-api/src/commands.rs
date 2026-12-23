//! Commands and filters accepted by the application service.

use serde::{Deserialize, Serialize};

use ft_domain::{DatasetId, Selection};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum Filter {
    #[default]
    All,
    PassOnly,
    FailOnly,
    FirstFail,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum GroupBy {
    #[default]
    Filename,
    LotNo,
    Site,
    Tester,
}

impl GroupBy {
    /// UI/legacy label. Kept separate from the serialized identifier so old
    /// scripts and the original UI text remain readable.
    pub fn label(self) -> &'static str {
        match self {
            Self::Filename => "Filename",
            Self::LotNo => "Lot No",
            Self::Site => "Site",
            Self::Tester => "Tester",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum ScopeMode {
    #[default]
    Global,
    Current,
    Custom,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct ChartScope {
    pub mode: ScopeMode,
    pub datasets: Vec<DatasetId>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ExportFormat {
    Svg,
    Pdf,
    Csv,
    Xlsx,
    Png,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Command {
    LoadSources {
        paths: Vec<String>,
    },
    Parse {
        datasets: Vec<DatasetId>,
    },
    RemoveDataset {
        dataset: DatasetId,
    },
    ClearDatasets,
    SetActiveDataset {
        dataset: DatasetId,
    },
    SetDatasetScope {
        datasets: Vec<DatasetId>,
    },
    SetChartScope {
        chart: String,
        mode: ScopeMode,
        datasets: Vec<DatasetId>,
    },
    SetFilter {
        filter: Filter,
    },
    SetGroupBy {
        group_by: GroupBy,
    },
    Select {
        dataset: DatasetId,
        selection: Selection,
    },
    Export {
        path: String,
        format: ExportFormat,
    },
    RunScript {
        source: String,
    },
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CommandReceipt {
    pub command_id: u64,
    pub accepted: bool,
    pub message: Option<String>,
}
