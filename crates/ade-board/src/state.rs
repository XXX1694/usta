use std::path::PathBuf;
use std::sync::{Arc, OnceLock};
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};

use crate::compare::Seen;
use crate::limit::Limit;
use crate::looks::Look;

#[derive(Clone, Debug, Default)]
pub struct BoardState {
    pub limit: Limit,
    pub runs: Vec<Arc<RunState>>,
}

impl BoardState {
    pub fn run(&self, id: &str) -> Option<&Arc<RunState>> {
        self.runs.iter().find(|run| run.id == id)
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RunIs {
    #[default]
    Going,
    Passed,
    Failed,
    Stopped,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct RunState {
    pub id: String,
    pub owner: String,
    pub scenario: String,
    pub begun: String,
    #[serde(serialize_with = "in_seconds", deserialize_with = "from_seconds")]
    pub took: Option<Duration>,
    pub is: RunIs,
    pub steps: Vec<String>,
    pub lanes: Vec<LaneState>,
    pub differences: Vec<Difference>,
    pub conclusion: String,
    pub report: Option<PathBuf>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(tag = "is", rename_all = "snake_case")]
pub enum LaneIs {
    #[default]
    New,
    Waiting {
        why: String,
    },
    Preparing,
    Playing {
        step: usize,
    },
    Tidying,
    Passed,
    Failed {
        step: Option<usize>,
        why: String,
    },
    Stopped,
}

impl LaneIs {
    pub fn is_over(&self) -> bool {
        matches!(
            self,
            LaneIs::Passed | LaneIs::Failed { .. } | LaneIs::Stopped
        )
    }
}

#[derive(Clone, Debug, Default)]
pub struct Curtain(Arc<OnceLock<Instant>>);

impl Curtain {
    pub fn fall(&self) {
        let _ = self.0.set(Instant::now());
    }

    pub fn hides(&self, taken: Instant) -> bool {
        self.0.get().is_some_and(|fell| taken > *fell)
    }
}

impl PartialEq for Curtain {
    fn eq(&self, _: &Self) -> bool {
        true
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct LaneState {
    pub name: String,
    pub device: String,
    pub platform: String,
    pub variant: String,
    #[serde(skip)]
    pub screen: Option<String>,
    #[serde(skip)]
    pub curtain: Curtain,
    pub state: LaneIs,
    pub steps: Vec<StepState>,
    pub left_changed: Vec<String>,
    pub still: Option<PathBuf>,
    pub film: Option<PathBuf>,
    pub unseen: Option<String>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum StepIs {
    #[default]
    Ahead,
    Now,
    Passed,
    NotChecked,
    Failed,
    NotReached,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct StepState {
    pub is: StepIs,
    #[serde(serialize_with = "in_seconds", deserialize_with = "from_seconds")]
    pub took: Option<Duration>,
    pub why: Option<String>,
    pub seen: Option<Seen>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub look: Option<Look>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub no_look: Option<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DifferenceIs {
    Result,
    Text,
    Missing,
    Time,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Difference {
    pub step: usize,
    pub lane: usize,
    pub is: DifferenceIs,
    pub words: String,
}

fn in_seconds<S: serde::Serializer>(
    time: &Option<Duration>,
    serializer: S,
) -> Result<S::Ok, S::Error> {
    time.map(|time| (time.as_secs_f64() * 1000.0).round() / 1000.0)
        .serialize(serializer)
}

fn from_seconds<'de, D: serde::Deserializer<'de>>(
    deserializer: D,
) -> Result<Option<Duration>, D::Error> {
    let seconds = Option::<f64>::deserialize(deserializer)?;
    Ok(seconds.and_then(|seconds| Duration::try_from_secs_f64(seconds).ok()))
}
