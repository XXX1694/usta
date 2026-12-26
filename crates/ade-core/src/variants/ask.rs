use serde::{Deserialize, Serialize};

use super::VariantsDraft;
use crate::ids::VariantGroupId;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum VariantsDo {
    Add(Box<VariantsDraft>),
    Take {
        group: VariantGroupId,
        no: u8,
    },
    TakeNone(VariantGroupId),
    Rethink(VariantGroupId),
    SnapAgain {
        group: VariantGroupId,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        page: Option<String>,
    },
    Remove(VariantGroupId),
    LeaveToThePerson {
        group: VariantGroupId,
        no: u8,
    },
    TakeAway {
        group: VariantGroupId,
        no: u8,
    },
}
