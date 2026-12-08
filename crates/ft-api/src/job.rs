//! Job identity, progress and completion events.

use serde::{Deserialize, Serialize};

use ft_domain::DatasetId;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct JobId(pub u64);

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct JobProgress {
    pub current: u64,
    pub total: u64,
    pub message: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum JobEvent {
    Started { job: JobId },
    Progress { job: JobId, progress: JobProgress },
    DatasetLoaded { job: JobId, dataset: DatasetId },
    Finished { job: JobId, message: String },
    Failed { job: JobId, message: String },
    Cancelled { job: JobId },
}
