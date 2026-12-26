use ade_core::goal::GoalEnd;
use serde_json::{Map, Value};

use crate::readiness::CliVersion;

pub(super) const GOAL: &str = "goal_status";
const UNDERSTOOD: [&str; 8] = [
    "type",
    "met",
    "sentinel",
    "condition",
    "reason",
    "iterations",
    "durationMs",
    "tokens",
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GoalNews {
    Set,
    GoesOn,
    Ended(GoalEnd),
}

fn is_a_no(value: &Value) -> bool {
    matches!(value, Value::Null | Value::Bool(false))
}

fn says_something_else(told: &Map<String, Value>) -> bool {
    let mut others = told
        .iter()
        .filter(|(name, _)| !UNDERSTOOD.contains(&name.as_str()));
    others.any(|(_, value)| !is_a_no(value))
}

pub(super) fn news(told: &Value, at: Option<&str>, version: Option<&str>) -> Option<GoalNews> {
    let told = told.as_object()?;
    let says = |name: &str| told.get(name).and_then(Value::as_bool);
    if told.get("type")?.as_str()? != GOAL {
        return None;
    }
    if !says("met")? {
        let is_new = says("sentinel") == Some(true);
        return Some(if is_new {
            GoalNews::Set
        } else {
            GoalNews::GoesOn
        });
    }
    let version = version.and_then(CliVersion::parse);
    let tells_why = version.is_some_and(|version| version >= CliVersion::TELLS_WHY_A_GOAL_ENDED);
    let took = told.get("durationMs").and_then(Value::as_u64);
    Some(GoalNews::Ended(GoalEnd {
        at: at?.parse().ok()?,
        took_seconds: took.map(|took| took / 1_000),
        is_reached: tells_why && !says_something_else(told),
    }))
}
