use std::time::Duration;

use ade_core::{AgentStatus, EventBus, PermissionDecision, TaskSession};
use tokio::time::Instant;

use super::Live;
use super::asks::Ask;
use super::crew::commands_among;
use super::running::{Outcome, settled};
use crate::agent::{Agent, Whose};
use crate::event::BackgroundTask;

const REPORTED: &str = "A subagent reported back";
const WENT_QUIET: &str = "The subagents went quiet";
const NOTHING_HEARD: &str = "The agent went quiet";
const COMPACTING: &str = "Compacting context";
const COMPACTED: &str = "Context compacted";
const CONTINUING: &str = "Continuing after compacting";
const INTERRUPTED: &str = ade_core::STOPPED_BY_THE_PERSON;
const UNFINISHED: &str = "Did not finish";
const ON_COMMAND: &str = "manual";
const LONGEST_COMMAND: Duration = Duration::from_secs(15 * 60);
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
    activity: Option<String>,
    attention: Option<String>,
}

impl Rest {
    fn of(session: &TaskSession) -> Self {
        Self {
            status: session.agent_status,
            activity: session.activity.clone(),
            attention: session.attention.clone(),
        }
    }
}

pub(super) struct Compaction {
    before: Option<Rest>,
    done: bool,
}

impl Live {
    pub(super) fn busy(&mut self, by: &Agent, activity: impl Into<String>) {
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
        self.busy(&Agent::Main, "Thinking");
    }

    pub(super) fn uses_a_tool(&mut self, by: &Agent, activity: String) {
        let unannounced = by.is_main() && self.turn == Turn::Over;
        self.busy(by, activity);
        if unannounced {
            self.turn = Turn::Unannounced;
        }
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

    pub(super) fn tell(&mut self, line: String) {
        if self.turn != Turn::Over || self.crew.line().is_none() {
            self.session.activity = Some(line);
        }
    }

    pub(super) fn end_turn(&mut self, said: impl Into<String>) {
        self.turn = Turn::Over;
        match self.crew.line() {
            Some(line) => self.working(line),
            None => self.rest(said),
        }
    }

    pub(super) fn rest(&mut self, activity: impl Into<String>) {
        self.session.activity = Some(activity.into());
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
        self.session.attention = None;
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
            _ => self.working("Working"),
        }
    }

    pub(super) fn waits_for_subagents(&self) -> bool {
        self.turn == Turn::Over && self.crew.line().is_some()
    }

    pub(super) fn let_tools_go(&mut self, whose: Whose<'_>, why: &str, bus: &EventBus) {
        for row in self.tools.end_all(whose) {
            bus.publish_trace(settled(row, Outcome::Failed(why.to_owned())));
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
        self.cancel_asks(Whose::Only(by), PermissionDecision::Cancelled, bus);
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
            self.working(self.crew.line().unwrap_or_else(|| REPORTED.to_owned()));
        } else if asked {
            self.resume();
        }
    }

    pub(super) fn waits_on(&self, by: &Agent) -> bool {
        self.asks
            .iter()
            .any(|ask| ask.is_waiting() && ask.by() == by)
    }

    pub(super) fn interrupted(&mut self, by: &Agent, bus: &EventBus) {
        let asked = self.waits_on(by);
        self.cancel_asks(Whose::Only(by), PermissionDecision::Cancelled, bus);
        self.let_tools_go(Whose::Only(by), INTERRUPTED, bus);
        self.close_message(by, bus);
        if !by.is_main() {
            if asked {
                self.resume();
            }
            return;
        }
        for gone in self.crew.turn_interrupted() {
            self.let_tools_go(Whose::Only(&gone), INTERRUPTED, bus);
        }
        self.drop_checks(bus);
        let compacting = self.compaction.as_ref().is_some_and(|it| !it.done);
        if compacting {
            self.rest_as_before();
        } else if self.turn != Turn::Over || self.session.trouble.is_none() {
            self.end_turn(INTERRUPTED);
        }
    }

    pub(super) fn leave(&mut self, bus: &EventBus) {
        self.cancel_asks(Whose::Everyone, PermissionDecision::Cancelled, bus);
        self.let_tools_go(Whose::Everyone, UNFINISHED, bus);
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
            self.working(COMPACTING);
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
        self.working(COMPACTING);
    }

    pub(super) fn compacted(&mut self) {
        self.has_room_again();
        if self.compaction.is_some() {
            self.rest_as_before();
        } else if self.turn != Turn::Over {
            self.working(CONTINUING);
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
                self.session.activity.clone_from(&rest.activity);
                self.session.attention.clone_from(&rest.attention);
            }
            (_, Some(line)) => self.working(line),
            (Some(_), None) => self.working(REPORTED),
            (None, None) => self.rest(COMPACTED),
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
            self.rest(NOTHING_HEARD);
        } else {
            self.rest(WENT_QUIET);
        }
        self.settle(&before, bus);
    }
}

#[cfg(test)]
mod tests;
