use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::QueueDraft;
use crate::ids::QueueTaskId;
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
}
