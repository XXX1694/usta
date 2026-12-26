use ade_words::Told;
use chrono::{DateTime, TimeDelta, Utc};

use super::{AgentStatus, TaskSession};
use crate::fact::{self, Fact, Line, Memory};
use crate::time;
use crate::toil::Toil;

const SILENCE: TimeDelta = TimeDelta::minutes(3);

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Doing {
    pub act: Fact,
    pub since: Option<DateTime<Utc>>,
}

impl Doing {
    pub fn toil(&self) -> Toil {
        self.act.toil()
    }

    pub fn lasts(&self, now: DateTime<Utc>) -> TimeDelta {
        let since = self.since.unwrap_or(now);
        (now - since).max(TimeDelta::zero())
    }
}

impl TaskSession {
    pub fn does(&mut self, activity: impl Into<Line>) {
        let Line { text, fact } = activity.into();
        let goes_on = self.activity.as_ref() == Some(&text) && self.activity_fact == fact;
        if !goes_on {
            self.activity_since = Some(time::now());
        }
        self.activity = Some(text);
        self.activity_fact = fact;
        self.activity_note = None;
    }

    pub fn does_and_asks_as(&mut self, other: &Self) {
        self.activity.clone_from(&other.activity);
        self.activity_fact.clone_from(&other.activity_fact);
        self.activity_since = other.activity_since;
        self.activity_note.clone_from(&other.activity_note);
        self.attention.clone_from(&other.attention);
        self.attention_fact.clone_from(&other.attention_fact);
    }

    pub fn begins(&mut self, step: impl Into<Line>) {
        self.goes_back_to(step, time::now());
    }

    pub fn goes_back_to(&mut self, step: impl Into<Line>, since: DateTime<Utc>) {
        self.does(step);
        self.activity_since = Some(since);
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

    pub fn was_interrupted(&self) -> bool {
        let doing = self.doing();
        doing.is_some_and(|doing| doing.act.is(&Told::Interrupted))
    }

    pub fn was_let_go(&self) -> bool {
        let is_at_rest = self.agent_status == AgentStatus::Done && self.trouble.is_none();
        let has_finished = || {
            let doing = self.doing();
            doing.is_some_and(|doing| doing.act.is(&Told::LetGo))
        };
        is_at_rest && (has_finished() || self.was_interrupted())
    }

    pub fn rests_as(&self) -> AgentStatus {
        match self.was_let_go() && self.diff.files > 0 {
            true => AgentStatus::ReadyForReview,
            false => self.agent_status,
        }
    }

    pub fn doing(&self) -> Option<Doing> {
        let text = self.activity.as_deref()?;
        let known = self.activity_fact.as_ref();
        Some(Doing {
            act: fact::fact_of(text, known, Memory::AnySentence)?,
            since: self.activity_since,
        })
    }

    pub fn silent_for(&self, now: DateTime<Utc>) -> Option<TimeDelta> {
        if !self.main_agent_works() {
            return None;
        }
        let is_between = self
            .doing()
            .is_none_or(|doing| doing.act.is(&Told::Thinking) || doing.act.is(&Told::Working));
        let silence = now - self.heard_at?;
        (is_between && silence >= SILENCE).then_some(silence)
    }

    pub fn asking(&self) -> Option<Fact> {
        let text = self.attention.as_deref()?;
        fact::fact_of(text, self.attention_fact.as_ref(), Memory::AnySentence)
    }

    pub fn toil(&self) -> Toil {
        let text = self.activity.as_deref();
        let fact = self.activity_fact.as_ref();
        let fact = fact.filter(|fact| text.is_some_and(|text| fact.is_told_by(text)));
        fact.map_or_else(|| Toil::of(text), Fact::toil)
    }

    pub fn activity_said(&self) -> Option<String> {
        let text = self.activity.as_deref()?;
        let fact = self.activity_fact.as_ref();
        Some(fact::said(text, fact, Memory::WholeSentences))
    }

    pub fn attention_said(&self) -> Option<String> {
        let text = self.attention.as_deref()?;
        let fact = self.attention_fact.as_ref();
        Some(fact::said(text, fact, Memory::WholeSentences))
    }

    pub fn may_have_come_to_rest(&mut self, before: AgentStatus) {
        self.may_have_rested_since(before, time::now());
    }

    pub fn may_have_rested_since(&mut self, before: AgentStatus, at: DateTime<Utc>) {
        let is_busy =
            |status: AgentStatus| matches!(status, AgentStatus::Working | AgentStatus::NeedsYou);
        if is_busy(before) && !is_busy(self.agent_status) {
            self.rested_at = Some(at);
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
