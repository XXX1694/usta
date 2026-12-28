use std::time::Duration;

use ade_core::{AgentStatus, EventBus, Fact, Line, TaskSession};
use ade_words::Told;
use chrono::{DateTime, Utc};
use tokio::time::Instant;

use super::Live;
use super::afterwards::End;
use super::asks::Ask;
use super::crew::commands_among;
use super::running::{Outcome, settled};
use crate::agent::{Agent, Whose};
use crate::describe::{activity, note};
use crate::event::BackgroundTask;

const ON_COMMAND: &str = "manual";
const LONGEST_COMMAND: Duration = Duration::from_secs(15 * 60);
const STEP_STANDS: Duration = Duration::from_secs(2);
const REPORT_DUE: Duration = Duration::from_secs(2 * 60);

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) enum Turn {
    #[default]
    Over,
    Open,
    Unannounced,
}

struct Rest {
    status: AgentStatus,
    activity: (Option<String>, Option<Fact>),
    attention: (Option<String>, Option<Fact>),
}

impl Rest {
    fn of(session: &TaskSession) -> Self {
        Self {
            status: session.agent_status,
            activity: (session.activity.clone(), session.activity_fact.clone()),
            attention: (session.attention.clone(), session.attention_fact.clone()),
        }
    }
}

pub(super) struct StepOver {
    began: Option<DateTime<Utc>>,
    at: DateTime<Utc>,
    turns: Instant,
}

pub(super) struct Compaction {
    before: Option<Rest>,
    done: bool,
}

impl Live {
    pub(super) fn busy(&mut self, by: &Agent, activity: impl Into<Line>) {
        match by {
            Agent::Main => {
                self.open_turn();
                self.working(activity);
            }
            Agent::Sub(id) => {
                self.crew.works(id);
                self.show_crew();
            }
        }
    }

    pub(super) fn open_turn(&mut self) {
        if self.turn == Turn::Over {
            self.turn = Turn::Open;
        }
        self.compaction = None;
        self.goes_well();
    }

    pub(super) fn announce_turn(&mut self) {
        self.turn = Turn::Open;
        self.busy(&Agent::Main, Told::Thinking);
    }

    pub(super) fn uses_a_tool(&mut self, by: &Agent, step: Line, note: Option<String>) {
        let unannounced = by.is_main() && self.turn == Turn::Over;
        self.busy(by, step.clone());
        if by.is_main() {
            self.session.begins(step);
            self.session.activity_note = note;
        }
        if unannounced {
            self.turn = Turn::Unannounced;
        }
    }

    pub(super) fn is_let_through(&mut self, by: &Agent) {
        match by {
            Agent::Main if self.turn == Turn::Over => self.turn = Turn::Unannounced,
            Agent::Main => {}
            Agent::Sub(id) => self.crew.works(id),
        }
    }

    pub(super) fn a_step_is_over(&mut self, by: &Agent) {
        if !by.is_main() || self.turn == Turn::Over {
            return;
        }
        if !self.goes_on_with_a_step() {
            self.step_over = Some(StepOver {
                began: self.session.activity_since,
                at: ade_core::time::now(),
                turns: Instant::now() + STEP_STANDS,
            });
        }
    }

    pub(super) fn turns_to_thinking_at(&self) -> Option<Instant> {
        self.step_over.as_ref().map(|over| over.turns)
    }

    pub(super) fn thinks_again(&mut self, bus: &EventBus) {
        let Some(over) = self.step_over.take() else {
            return;
        };
        let is_the_same = self.session.activity_since == over.began;
        let works = self.session.agent_status == AgentStatus::Working;
        if !is_the_same || !works || self.turn == Turn::Over {
            return;
        }
        let before = self.session.clone();
        self.session.goes_back_to(Told::Thinking, over.at);
        self.settle(&before, bus);
    }

    fn goes_on_with_a_step(&mut self) -> bool {
        let Some((tool, input, since)) = self.tools.goes_on(&Agent::Main) else {
            return false;
        };
        let step = activity(tool, input, None, self.place());
        let note = note(tool, input);
        self.session.goes_back_to(step, since);
        self.session.activity_note = note;
        true
    }

    pub(super) fn show_crew(&mut self) {
        let held = matches!(
            self.session.agent_status,
            AgentStatus::NeedsYou | AgentStatus::GateFailed
        );
        if self.turn == Turn::Over
            && !held
            && let Some(line) = self.crew.line()
        {
            self.working(line);
        }
    }

    pub(super) fn tell(&mut self, line: Line) {
        if self.turn != Turn::Over || self.crew.line().is_none() {
            self.session.does(line);
        }
    }

    pub(super) fn end_turn(&mut self, said: impl Into<Line>) {
        self.turn = Turn::Over;
        match self.crew.line() {
            Some(line) => self.working(line),
            None => self.rest(said),
        }
    }

    pub(super) fn rest(&mut self, activity: impl Into<Line>) {
        self.session.does(activity);
        self.settle_down();
    }

    fn settle_down(&mut self) {
        if self.asks.iter().any(Ask::is_waiting) {
            return;
        }
        if !self.session.agent_status.is_ended() {
            self.session.agent_status = if self.session.diff.files > 0 {
                AgentStatus::ReadyForReview
            } else {
                AgentStatus::Idle
            };
        }
        self.session.asks_for_nothing();
    }

    pub(super) fn resume(&mut self) {
        if self.session.agent_status != AgentStatus::NeedsYou
            || self.asks.iter().any(Ask::is_waiting)
        {
            return;
        }
        match (self.turn, self.crew.line()) {
            (Turn::Over, Some(line)) => self.working(line),
            (Turn::Over, None) => self.settle_down(),
            _ => {
                self.working(Told::Working);
                self.goes_on_with_a_step();
            }
        }
    }

    pub(super) fn waits_for_subagents(&self) -> bool {
        self.turn == Turn::Over && self.crew.line().is_some()
    }

    pub(super) fn let_tools_go(&mut self, whose: Whose<'_>, why: &Told, bus: &EventBus) {
        for row in self.tools.end_all(whose) {
            bus.publish_trace(settled(row, Outcome::Failed(why.in_english())));
        }
        self.calls_are_over(whose);
    }

    fn forget_tools_of(&mut self, by: &Agent, bus: &EventBus) {
        for row in self.tools.end_all(Whose::Only(by)) {
            bus.publish_trace(settled(row, Outcome::Unheard));
        }
        self.calls_are_over(Whose::Only(by));
    }

    pub(super) fn turn_is_past(&mut self, by: &Agent, bus: &EventBus) {
        self.cancel_asks(Whose::Only(by), End::Passed, bus);
        self.forget_tools_of(by, bus);
    }

    pub(super) fn count_the_crew(&mut self, tasks: &[BackgroundTask], bus: &EventBus) {
        self.session.commands_left_running = commands_among(tasks);
        let asking: Vec<Agent> = self
            .asks
            .iter()
            .filter(|ask| ask.is_waiting())
            .map(|ask| ask.by().clone())
            .collect();
        for gone in self.crew.listed(tasks, &asking) {
            self.forget_tools_of(&gone, bus);
            self.left_without_a_word(&gone, bus);
        }
    }

    pub(super) fn subagent_stopped(&mut self, by: &Agent, bus: &EventBus) {
        let Agent::Sub(id) = by else {
            return;
        };
        let asked = self.waits_on(by);
        let worked = self.crew.left(id);
        self.turn_is_past(by, bus);
        let held = self.session.agent_status != AgentStatus::Working && !asked;
        if self.turn == Turn::Over && worked && !held {
            self.working(
                self.crew
                    .line()
                    .unwrap_or_else(|| Told::ASubagentReported.into()),
            );
        } else if asked {
            self.resume();
        }
    }

    pub(super) fn waits_on(&self, by: &Agent) -> bool {
        self.asks
            .iter()
            .any(|ask| ask.is_waiting() && ask.by() == by)
    }

    pub(super) fn interrupted(&mut self, by: &Agent, end: End, bus: &EventBus) {
        let asked = self.waits_on(by);
        self.cancel_asks(Whose::Only(by), end, bus);
        self.let_tools_go(Whose::Only(by), &Told::Interrupted, bus);
        self.close_message(by, bus);
        if !by.is_main() {
            if asked {
                self.resume();
            }
            return;
        }
        for gone in self.crew.turn_interrupted() {
            self.let_tools_go(Whose::Only(&gone), &Told::Interrupted, bus);
        }
        self.drop_checks(bus);
        let compacting = self.compaction.as_ref().is_some_and(|it| !it.done);
        if compacting {
            self.rest_as_before();
        } else if self.turn != Turn::Over || self.session.trouble.is_none() {
            self.forgets_the_pass();
            self.session.stopped_at = Some(ade_core::time::now());
            self.end_turn(Told::Interrupted);
        }
    }

    pub(super) fn leave(&mut self, bus: &EventBus) {
        self.cancel_asks(Whose::Everyone, End::Left, bus);
        self.let_tools_go(Whose::Everyone, &Told::DidNotFinish, bus);
        self.drop_checks(bus);
        self.close_message(&Agent::Main, bus);
        self.crew.dismissed();
        self.session.commands_left_running = 0;
        self.compaction = None;
        self.turn = Turn::Over;
    }

    pub(super) fn leave_if_ended(&mut self, bus: &EventBus) {
        if self.session.agent_status.is_ended() {
            let before = self.session.clone();
            self.leave(bus);
            self.settle(&before, bus);
        }
    }

    pub(super) fn compacting(&mut self, trigger: &str) {
        let asked = trigger == ON_COMMAND;
        if self.turn != Turn::Over && !asked {
            self.working(Told::Compacting);
            return;
        }
        if self.session.agent_status.is_ended() || self.asks.iter().any(Ask::is_waiting) {
            return;
        }
        let before = match self.compaction.take() {
            Some(Compaction {
                before,
                done: false,
            }) => before,
            _ => (self.turn == Turn::Over).then(|| Rest::of(&self.session)),
        };
        self.turn = Turn::Over;
        self.compaction = Some(Compaction {
            before,
            done: false,
        });
        self.working(Told::Compacting);
    }

    pub(super) fn compacted(&mut self) {
        self.has_room_again();
        if self.compaction.is_some() {
            self.rest_as_before();
        } else if self.turn != Turn::Over {
            self.working(Told::GoesOnAfterCompacting);
        }
    }

    pub(super) fn rest_as_before(&mut self) {
        let Some(compaction) = self.compaction.as_mut() else {
            return;
        };
        compaction.done = true;
        match (&compaction.before, self.crew.line()) {
            (Some(rest), _) if rest.status != AgentStatus::Working => {
                self.session.agent_status = rest.status;
                let (activity, attention) = (rest.activity.clone(), rest.attention.clone());
                (self.session.activity, self.session.activity_fact) = activity;
                (self.session.attention, self.session.attention_fact) = attention;
            }
            (_, Some(line)) => self.working(line),
            (Some(_), None) => self.working(Told::ASubagentReported),
            (None, None) => self.rest(Told::Compacted),
        }
    }

    pub(super) fn notice_silence(&mut self, now: Instant, bus: &EventBus) {
        let compacting = self.compaction.as_ref().is_some_and(|it| !it.done);
        let unannounced = self.turn == Turn::Unannounced;
        let busy = compacting || unannounced || self.crew.line().is_some();
        let patience = if busy { LONGEST_COMMAND } else { REPORT_DUE };
        let waits = self.turn != Turn::Open
            && self.gate.is_none()
            && self.session.agent_status == AgentStatus::Working;
        if !waits || now.saturating_duration_since(self.stirred) < patience {
            return;
        }
        let before = self.session.clone();
        for gone in self.crew.dismissed() {
            self.forget_tools_of(&gone, bus);
        }
        if unannounced {
            self.turn_is_past(&Agent::Main, bus);
            self.turn = Turn::Over;
        }
        if compacting {
            self.rest_as_before();
        } else if unannounced {
            self.rest(Told::AgentWentQuiet);
        } else {
            self.rest(Told::SubagentsWentQuiet);
        }
        self.settle(&before, bus);
    }
}

#[cfg(test)]
mod tests;
