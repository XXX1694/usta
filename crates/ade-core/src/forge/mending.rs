use serde::{Deserialize, Serialize};

use super::repair::{Wait, WhyOff};
use super::repo::PrId;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", content = "to", rename_all = "snake_case")]
pub enum MendAsk {
    On(PrId),
    Off,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", content = "to", rename_all = "snake_case")]
pub enum MendStand {
    Armed,
    Fixes { nth: usize, checks: Vec<String> },
    Waits(Wait),
    Stopped(WhyOff),
    Done(usize),
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Mending {
    pub pr: PrId,
    pub head: Option<String>,
    pub stand: MendStand,
}

impl Mending {
    pub fn is_on(&self) -> bool {
        !matches!(self.stand, MendStand::Stopped(_))
    }
}
