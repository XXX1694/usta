use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::{QueueDraft, RoutineDraft};
use crate::ids::{QueueTaskId, RoutineId};
use crate::variants::VariantsDo;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct QueueAsk {
    pub request: Uuid,
    #[serde(rename = "do")]
    pub wants: QueueDo,
}

impl QueueAsk {
    pub fn new(wants: QueueDo) -> Self {
        Self {
            request: Uuid::now_v7(),
            wants,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum QueueDo {
    Add(QueueDraft),
    Several(Vec<QueueDraft>),
    Edit(QueueTaskId, QueueDraft),
    Move {
        task: QueueTaskId,
        before: Option<QueueTaskId>,
    },
    Remove(QueueTaskId),
    Start(QueueTaskId),
    Stop(QueueTaskId),
    StopAll,
    Again(QueueTaskId),
    Pause,
    WaitForThePerson,
    Resume,
    SpendReserve,
    KeepReserve,
    Set {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        at_once: Option<u8>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        reserve: Option<u8>,
    },
    Seen(Vec<QueueTaskId>),
    Variants(VariantsDo),
    Routine(RoutineDo),
}

impl QueueDo {
    pub fn is_lost_on_an_earlier_host(&self) -> bool {
        let has_an_issue = |draft: &QueueDraft| draft.issue.is_some();
        match self {
            Self::Several(_) => true,
            Self::Add(draft) | Self::Edit(_, draft) => has_an_issue(draft),
            Self::Routine(RoutineDo::Add(routine) | RoutineDo::Edit(_, routine)) => {
                has_an_issue(&routine.task)
            }
            _ => false,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RoutineDo {
    Add(RoutineDraft),
    Edit(RoutineId, RoutineDraft),
    Turn(RoutineId, bool),
    RunNow(RoutineId),
    Remove(RoutineId),
}
