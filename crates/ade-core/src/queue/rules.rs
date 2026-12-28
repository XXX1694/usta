use chrono::{DateTime, TimeDelta, Utc};
use serde::{Deserialize, Serialize};

use super::LidHold;
use crate::trouble::Cause;

pub const MOST_AT_ONCE: u8 = 4;
pub const RESERVES: [u8; 4] = [0, 10, 20, 30];

const AT_ONCE: u8 = 2;
const RESERVE: u8 = 20;
const SAME_RESET: TimeDelta = TimeDelta::minutes(5);

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct QueueRules {
    pub paused: bool,
    #[serde(default)]
    pub why: Option<Cause>,
    pub at_once: u8,
    pub reserve: u8,
    #[serde(default)]
    pub spends_until: Option<DateTime<Utc>>,
    #[serde(default)]
    pub lid: LidHold,
}

impl Default for QueueRules {
    fn default() -> Self {
        Self {
            paused: false,
            why: None,
            at_once: AT_ONCE,
            reserve: RESERVE,
            spends_until: None,
            lid: LidHold::Rests,
        }
    }
}

impl QueueRules {
    pub fn set(mut self, at_once: Option<u8>, reserve: Option<u8>) -> Self {
        if let Some(at_once) = at_once {
            self.at_once = at_once.clamp(1, MOST_AT_ONCE);
        }
        if let Some(reserve) = reserve.filter(|reserve| RESERVES.contains(reserve)) {
            self.reserve = reserve;
        }
        self
    }

    pub fn keeps_the_reserve(&self, now: DateTime<Utc>) -> bool {
        self.reserve > 0 && self.spends_until.is_none_or(|until| until <= now)
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PlanWindow {
    FiveHour,
    Weekly,
    Model(String),
}

const OF_A_MODEL: &str = "model:";

impl PlanWindow {
    pub fn code(&self) -> String {
        match self {
            PlanWindow::FiveHour => "five_hour".to_owned(),
            PlanWindow::Weekly => "weekly".to_owned(),
            PlanWindow::Model(name) => format!("{OF_A_MODEL}{name}"),
        }
    }

    pub fn of_code(code: &str) -> Option<Self> {
        match code {
            "five_hour" => Some(PlanWindow::FiveHour),
            "weekly" => Some(PlanWindow::Weekly),
            other => other
                .strip_prefix(OF_A_MODEL)
                .map(|name| PlanWindow::Model(name.to_owned())),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlanSeen {
    pub window: PlanWindow,
    pub used: u8,
    pub resets_at: Option<DateTime<Utc>>,
    pub seen_at: DateTime<Utc>,
}

impl PlanSeen {
    pub fn used_at(&self, now: DateTime<Utc>) -> u8 {
        match self.resets_at {
            Some(reset) if reset <= now => 0,
            _ => self.used,
        }
    }

    pub fn learns(self, told: PlanSeen) -> PlanSeen {
        let (Some(known), Some(new)) = (self.resets_at, told.resets_at) else {
            let is_newer = told.seen_at >= self.seen_at;
            return if is_newer { told } else { self };
        };
        if (new - known).abs() > SAME_RESET {
            return if new > known { told } else { self };
        }
        let used = self.used.max(told.used);
        let latest = if told.seen_at >= self.seen_at {
            told
        } else {
            self
        };
        PlanSeen { used, ..latest }
    }
}
