use ade_bridge::{Greeting, PLAN_TOOL};
use ade_core::{
    AgentStatus, Cause, Fact, GateStatus, PlanSeen, PlanWindow, QueueNews, QueueReason, QueueStep,
    QueuedTask, TaskSession, TraceEvent, TracePayload, Trouble,
};
use ade_words::Told;
use chrono::{DateTime, TimeDelta, Utc};

const A_MINUTE: TimeDelta = TimeDelta::minutes(1);
const COMES_AGAIN_AFTER: TimeDelta = TimeDelta::minutes(15);
const AGENT_MAY_BE_GONE: TimeDelta = TimeDelta::seconds(5);
const TRIES_AFTER: [i64; 4] = [30, 60, 120, 300];
pub(super) const A_COMMAND_MAY_RUN: TimeDelta = TimeDelta::minutes(30);
const WHOLE: u8 = 100;

pub(crate) struct Sight<'a> {
    pub(crate) session: &'a TaskSession,
    pub(crate) card: Option<&'a TraceEvent>,
    pub(crate) last_said: Option<&'a str>,
    pub(crate) shows_a_menu: bool,
    pub(crate) greeting: Option<Greeting>,
    pub(crate) plan: &'a [PlanSeen],
    pub(crate) heard: Option<DateTime<Utc>>,
    pub(crate) now: DateTime<Utc>,
}

fn asked_by(card: &TraceEvent) -> QueueReason {
    match &card.payload {
        TracePayload::Permission { tool, .. } if tool == PLAN_TOOL => QueueReason::Plan,
        TracePayload::Permission { .. } => QueueReason::Permission,
        TracePayload::Question { .. } => QueueReason::Question,
        _ => QueueReason::Terminal,
    }
}

pub(crate) fn goes_on_at(
    trouble: &Trouble,
    plan: &[PlanSeen],
    resets: u32,
    now: DateTime<Utc>,
) -> DateTime<Utc> {
    let is_empty = |seen: &&PlanSeen| seen.used_at(now) >= WHOLE;
    let empty = plan.iter().filter(is_empty).filter_map(|it| it.resets_at);
    let named = trouble.resets_at.into_iter().chain(empty).max();
    let of_five_hours = || {
        let mut windows = plan.iter();
        let window = windows.find(|seen| seen.window == PlanWindow::FiveHour)?;
        window.resets_at.filter(|reset| *reset > now)
    };
    let soonest = match resets {
        0 => now,
        _ => now + COMES_AGAIN_AFTER,
    };
    match named.or_else(of_five_hours) {
        Some(reset) => (reset + A_MINUTE).max(soonest),
        None => {
            let nth = usize::try_from(resets).unwrap_or(usize::MAX);
            now + TimeDelta::minutes(TRIES_AFTER[nth.min(TRIES_AFTER.len() - 1)])
        }
    }
}

impl Sight<'_> {
    fn asks(&self) -> QueueReason {
        match (self.card, self.greeting) {
            (Some(card), _) => asked_by(card),
            (None, Some(Greeting::Trust)) => QueueReason::Trust,
            (None, Some(Greeting::FirstSetup)) => QueueReason::SignIn,
            (None, None) => QueueReason::Terminal,
        }
    }

    fn asks_in_words(&self) -> bool {
        let last = self.last_said.unwrap_or_default().trim_end();
        last.trim_end_matches(['*', '_', '`', ')', '"'])
            .ends_with('?')
    }

    fn fell(&self, task: &QueuedTask) -> Option<QueueNews> {
        let trouble = self.session.trouble.as_ref()?;
        let is_new = trouble.since >= task.changed_at && !trouble.is_over;
        is_new.then(|| match &trouble.cause {
            Cause::Limit(limit) => QueueNews::LimitReached {
                limit: limit.clone(),
                continue_at: goes_on_at(trouble, self.plan, task.resets, self.now),
            },
            cause => QueueNews::Fell(cause.clone()),
        })
    }

    fn has_rested(&self) -> bool {
        let session = self.session;
        let is_resting = matches!(
            session.agent_status,
            AgentStatus::Idle | AgentStatus::ReadyForReview | AgentStatus::GateFailed
        );
        is_resting && self.heard.is_some() && session.rested_at >= self.heard
    }

    fn was_interrupted(&self) -> bool {
        let by_the_person = Some(Fact::Told(Told::Interrupted));
        self.has_rested() && self.session.activity_fact == by_the_person
    }

    fn turn_ended(&self) -> Option<QueueNews> {
        let session = self.session;
        if session.gate_status == GateStatus::Running && self.heard.is_some() {
            return Some(self.ended_with(true));
        }
        let is_alone = !session.waits_for_subagents && !self.waits_for_a_command();
        let has_checks = session.gate_status != GateStatus::NotRun;
        (self.has_rested() && is_alone).then(|| self.ended_with(has_checks))
    }

    fn waits_for_a_command(&self) -> bool {
        let rested = self.session.rested_at;
        let is_early = rested.is_none_or(|rested| self.now - rested < A_COMMAND_MAY_RUN);
        self.session.commands_left_running > 0 && is_early
    }

    fn ended_with(&self, has_checks: bool) -> QueueNews {
        QueueNews::TurnEnded {
            has_checks,
            asks_in_words: self.asks_in_words(),
        }
    }

    fn checked(&self) -> Option<QueueNews> {
        match (self.session.gate_status, self.session.agent_status) {
            (GateStatus::Running, _) => None,
            (_, AgentStatus::Working) => Some(QueueNews::SentBack),
            (GateStatus::Passed, _) if self.waits_for_a_command() => None,
            (GateStatus::Passed, _) => Some(QueueNews::Passed {
                asks_in_words: self.asks_in_words(),
            }),
            (GateStatus::Failed, _) if !self.could_not_run() => {
                Some(QueueNews::DidNotPass(self.words()))
            }
            (GateStatus::NotRun, _) if self.has_just_rested() => None,
            (GateStatus::Failed | GateStatus::NotRun, _) => {
                Some(QueueNews::ChecksDidNotRun(self.words()))
            }
        }
    }

    fn has_a_new_turn(&self, task: &QueuedTask) -> bool {
        let turn = self.session.turn_started_at;
        turn.is_some_and(|began| began > task.changed_at)
    }

    fn goes_on_by_itself(&self, task: &QueuedTask) -> bool {
        let session = self.session;
        let by_claude = Some(Fact::Told(Told::GoesOnAfterTheLimit));
        let went_on = self.has_a_new_turn(task) || session.activity_fact == by_claude;
        went_on && session.agent_status == AgentStatus::Working
    }

    fn has_just_rested(&self) -> bool {
        let rested = self.session.rested_at;
        rested.is_some_and(|rested| self.now - rested < AGENT_MAY_BE_GONE)
    }

    fn could_not_run(&self) -> bool {
        let told = self.session.attention_fact.as_ref();
        matches!(told, Some(Fact::Told(Told::ChecksCouldNotRun { .. })))
    }

    fn words(&self) -> String {
        let session = self.session;
        let told = session.attention.clone();
        told.or_else(|| session.activity.clone())
            .unwrap_or_default()
    }

    pub(crate) fn news(&self, task: &QueuedTask) -> Option<QueueNews> {
        let status = self.session.agent_status;
        let is_asked = status == AgentStatus::NeedsYou || self.card.is_some() || self.shows_a_menu;
        let is_in_a_turn = matches!(task.step, QueueStep::Working | QueueStep::Asked);
        if (is_in_a_turn || task.step == QueueStep::Starting)
            && let Some(fell) = self.fell(task)
        {
            return Some(fell);
        }
        if (is_in_a_turn || task.step == QueueStep::Checking) && self.was_interrupted() {
            return (!task.was_interrupted()).then_some(QueueNews::Interrupted);
        }
        match task.step {
            QueueStep::Starting | QueueStep::Working if is_asked => {
                Some(QueueNews::Asks(self.asks()))
            }
            QueueStep::Asked if !is_asked && status == AgentStatus::Working => {
                Some(QueueNews::Answered)
            }
            QueueStep::Asked if !is_asked && task.started_at.is_none() => Some(QueueNews::Answered),
            QueueStep::Asked if task.was_interrupted() && !self.has_a_new_turn(task) => None,
            QueueStep::Working | QueueStep::Asked if !is_asked => self.turn_ended(),
            QueueStep::Checking => self.checked(),
            QueueStep::Limited if self.goes_on_by_itself(task) => Some(QueueNews::Heard),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests;
