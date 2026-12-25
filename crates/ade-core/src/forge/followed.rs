use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use super::pr::{Pr, PrState};
use super::repo::{PrId, Repo};
use crate::lack::Lack;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PrStage {
    Creating,
    #[default]
    Open,
    Merging,
    Queued,
    Merged,
    Closed,
}

impl From<PrState> for PrStage {
    fn from(state: PrState) -> Self {
        match state {
            PrState::Open => PrStage::Open,
            PrState::Queued => PrStage::Queued,
            PrState::Merged => PrStage::Merged,
            PrState::Closed => PrStage::Closed,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Followed {
    pub repo: Repo,
    pub branch: String,
    pub number: Option<u64>,
    pub stage: PrStage,
    #[serde(default)]
    pub seen: Option<Pr>,
    #[serde(default)]
    pub read_at: Option<DateTime<Utc>>,
    #[serde(default)]
    pub lack: Option<Lack>,
}

impl Followed {
    pub fn found(id: &PrId, branch: impl Into<String>) -> Self {
        Self {
            repo: id.repo.clone(),
            branch: branch.into(),
            number: Some(id.number),
            stage: PrStage::Open,
            seen: None,
            read_at: None,
            lack: None,
        }
    }

    pub fn id(&self) -> Option<PrId> {
        self.number.map(|number| self.repo.pr(number))
    }
}
