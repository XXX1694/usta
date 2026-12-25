use ade_words::Told;
use chrono::{DateTime, TimeDelta, Utc};

use super::{AgentStatus, TaskSession};
use crate::fact::{self, Fact, Line, Memory};
use crate::time;
use crate::toil::Toil;

const STEP_STANDS: TimeDelta = TimeDelta::seconds(2);
const SILENCE: TimeDelta = TimeDelta::minutes(3);

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Doing {
    pub act: Fact,
    pub since: Option<DateTime<Utc>>,
    pub until: Option<DateTime<Utc>>,
}

impl Doing {
    pub fn toil(&self) -> Toil {
        self.act.toil()
    }

    pub fn is_open(&self) -> bool {
        self.until.is_none()
    }

    pub fn lasts(&self, now: DateTime<Utc>) -> TimeDelta {
        let since = self.since.unwrap_or(now);
        (self.until.unwrap_or(now) - since).max(TimeDelta::zero())
    }

    pub fn turns_at(&self) -> Option<DateTime<Utc>> {
        self.until.map(|until| until + STEP_STANDS)
    }
}

impl TaskSession {
    pub fn does(&mut self, activity: impl Into<Line>) {
        let Line { text, fact } = activity.into();
        let goes_on = self.activity_until.is_none()
            && self.activity.as_ref() == Some(&text)
            && self.activity_fact == fact;
        if !goes_on {
            self.activity_since = Some(time::now());
        }
        self.activity = Some(text);
        self.activity_fact = fact;
        self.activity_until = None;
        self.activity_note = None;
    }

    pub fn begins(&mut self, step: impl Into<Line>) {
        self.goes_back_to(step, time::now());
    }

    pub fn goes_back_to(&mut self, step: impl Into<Line>, since: DateTime<Utc>) {
        self.does(step);
        self.activity_since = Some(since);
    }

    pub fn step_is_over(&mut self) {
        if self.activity.is_some() && self.activity_until.is_none() {
            self.activity_until = Some(time::now());
        }
    }

    pub fn asks_for(&mut self, attention: impl Into<Line>) {
        let Line { text, fact } = attention.into();
        self.attention = Some(text);
        self.attention_fact = fact;
    }

    pub fn asks_for_nothing(&mut self) {
        self.attention = None;
        self.attention_fact = None;
    }

    pub fn doing(&self) -> Option<Doing> {
        let text = self.activity.as_deref()?;
        let known = self.activity_fact.as_ref();
        Some(Doing {
            act: fact::fact_of(text, known, Memory::AnySentence)?,
            since: self.activity_since,
            until: self.activity_until,
        })
    }

    pub fn doing_at(&self, now: DateTime<Utc>) -> Option<Doing> {
        let doing = self.doing()?;
        let works = self.agent_status == AgentStatus::Working;
        match doing.turns_at().filter(|turns| works && *turns <= now) {
            Some(_) => Some(Doing {
                act: Told::Thinking.into(),
                since: doing.until,
                until: None,
            }),
            None => Some(doing),
        }
    }

    pub fn silent_for(&self, now: DateTime<Utc>) -> Option<TimeDelta> {
        if !self.main_agent_works() {
            return None;
        }
        let is_between = self.doing_at(now).is_none_or(|doing| {
            !doing.is_open() || doing.act.is(&Told::Thinking) || doing.act.is(&Told::Working)
        });
        let silence = now - self.heard_at?;
        (is_between && silence >= SILENCE).then_some(silence)
    }

    pub fn asking(&self) -> Option<Fact> {
        let text = self.attention.as_deref()?;
        fact::fact_of(text, self.attention_fact.as_ref(), Memory::AnySentence)
    }

    pub fn toil(&self) -> Toil {
        let doing = self.doing_at(time::now());
        doing.map(|doing| doing.toil()).unwrap_or_default()
    }

    pub fn activity_said(&self) -> Option<String> {
        let text = self.activity.as_deref()?;
        let fact = self.activity_fact.as_ref();
        Some(fact::said(text, fact, Memory::WholeSentences))
    }

    pub fn attention_said(&self) -> Option<String> {
        let text = self.attention.as_deref()?;
        let fact = self.attention_fact.as_ref();
        Some(fact::said(text, fact, Memory::AnySentence))
    }

    pub fn may_have_come_to_rest(&mut self, before: AgentStatus) {
        let is_busy =
            |status: AgentStatus| matches!(status, AgentStatus::Working | AgentStatus::NeedsYou);
        if is_busy(before) && !is_busy(self.agent_status) {
            self.rested_at = Some(time::now());
        }
    }

    pub fn is_seen(&mut self) {
        self.seen_at = self.seen_at.max(Some(time::now()));
    }

    pub fn has_news(&self) -> bool {
        let is_busy = matches!(
            self.agent_status,
            AgentStatus::Working | AgentStatus::NeedsYou
        );
        !is_busy && self.rested_at.is_some() && self.rested_at > self.seen_at
    }
}
