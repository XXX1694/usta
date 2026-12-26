use chrono::{DateTime, TimeDelta, Utc};
use serde::{Deserialize, Serialize};

use crate::queue::QueueStep;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Course {
    pub step: QueueStep,
    pub since: DateTime<Utc>,
    #[serde(default)]
    worked: i64,
    #[serde(default)]
    waited_for_the_person: i64,
    #[serde(default)]
    waited_for_the_plan: i64,
    #[serde(default)]
    pub asked: u32,
}

impl Course {
    pub fn begins(at: DateTime<Utc>) -> Self {
        Self {
            step: QueueStep::Waiting,
            since: at,
            worked: 0,
            waited_for_the_person: 0,
            waited_for_the_plan: 0,
            asked: 0,
        }
    }

    #[must_use]
    pub fn goes(mut self, step: QueueStep, at: DateTime<Utc>) -> Self {
        if step == self.step {
            return self;
        }
        let passed = (at - self.since).num_milliseconds().max(0);
        if self.step.holds_a_place() {
            self.worked += passed;
        } else if self.step == QueueStep::Asked {
            self.waited_for_the_person += passed;
        } else if self.step == QueueStep::Limited {
            self.waited_for_the_plan += passed;
        }
        if step == QueueStep::Asked {
            self.asked += 1;
        }
        (self.step, self.since) = (step, at);
        self
    }

    pub fn worked(&self) -> TimeDelta {
        TimeDelta::milliseconds(self.worked)
    }

    pub fn waited_for_the_person(&self) -> TimeDelta {
        TimeDelta::milliseconds(self.waited_for_the_person)
    }

    pub fn waited_for_the_plan(&self) -> TimeDelta {
        TimeDelta::milliseconds(self.waited_for_the_plan)
    }
}
