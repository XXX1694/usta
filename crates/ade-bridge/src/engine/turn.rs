use std::time::{Duration, Instant};

use ade_core::{AgentStatus, EventBus, PermissionDecision, TaskSession};

use super::Live;
use super::asks::Ask;
use super::running::{Outcome, settled};
use crate::agent::{Agent, Whose};
use crate::event::BackgroundTask;

const REPORTED: &str = "A subagent reported back";
const WENT_QUIET: &str = "The subagents went quiet";
const COMPACTING: &str = "Compacting the conversation";
const COMPACTED: &str = "Compacted the conversation";
const CONTINUING: &str = "Continuing after compacting";
const INTERRUPTED: &str = "Interrupted";
const UNFINISHED: &str = "Did not finish";
const ON_COMMAND: &str = "manual";
const LONGEST_COMMAND: Duration = Duration::from_secs(15 * 60);
const REPORT_DUE: Duration = Duration::from_secs(2 * 60);

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) enum Turn {
    #[default]
    Over,
    Open,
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
        self.turn = Turn::Open;
        self.compaction = None;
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
        if self.turn == Turn::Open || self.crew.line().is_none() {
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
            (Turn::Open, _) => self.working("Working"),
            (Turn::Over, Some(line)) => self.working(line),
            (Turn::Over, None) => self.settle_down(),
        }
    }

    pub(super) fn waits_for_subagents(&self) -> bool {
        self.turn == Turn::Over && self.crew.line().is_some()
    }

    pub(super) fn let_tools_go(&mut self, whose: Whose<'_>, why: &str, bus: &EventBus) {
        for row in self.tools.end_all(whose) {
            bus.publish_trace(settled(row, Outcome::Failed(why.to_owned())));
        }
    }

    fn forget_tools_of(&mut self, by: &Agent, bus: &EventBus) {
        for row in self.tools.end_all(Whose::Only(by)) {
            bus.publish_trace(settled(row, Outcome::Unheard));
        }
    }

    pub(super) fn turn_is_past(&mut self, by: &Agent, bus: &EventBus) {
        self.cancel_asks(Whose::Only(by), PermissionDecision::Cancelled, bus);
        self.forget_tools_of(by, bus);
    }

    pub(super) fn count_the_crew(&mut self, tasks: &[BackgroundTask], bus: &EventBus) {
        let asking: Vec<Agent> = self
            .asks
            .iter()
            .filter(|ask| ask.is_waiting())
            .map(|ask| ask.by().clone())
            .collect();
        for gone in self.crew.listed(tasks, &asking) {
            self.forget_tools_of(&gone, bus);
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
        } else {
            self.end_turn(INTERRUPTED);
        }
    }

    pub(super) fn leave(&mut self, bus: &EventBus) {
        self.cancel_asks(Whose::Everyone, PermissionDecision::Cancelled, bus);
        self.let_tools_go(Whose::Everyone, UNFINISHED, bus);
        self.drop_checks(bus);
        self.close_message(&Agent::Main, bus);
        self.crew.dismissed();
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
        if self.turn == Turn::Open && !asked {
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
        if self.compaction.is_some() {
            self.rest_as_before();
        } else if self.turn == Turn::Open {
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
        let busy = compacting || self.crew.line().is_some();
        let patience = if busy { LONGEST_COMMAND } else { REPORT_DUE };
        let waits = self.turn == Turn::Over
            && self.gate.is_none()
            && self.session.agent_status == AgentStatus::Working;
        if !waits || now.saturating_duration_since(self.stirred) < patience {
            return;
        }
        let before = self.session.clone();
        for gone in self.crew.dismissed() {
            self.forget_tools_of(&gone, bus);
        }
        if compacting {
            self.rest_as_before();
        } else {
            self.rest(WENT_QUIET);
        }
        self.settle(&before, bus);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const A: &str = "a0000000000000001";

    fn with_a_subagent_at_work() -> (Live, EventBus) {
        let mut live = Live::new(TaskSession::new("New session", "", "/work/harbor"));
        live.crew.meet(A, Some("Explore"));
        live.busy(&Agent::Main, "Thinking");
        live.busy(&Agent::Sub(A.to_owned()), "Reading");
        live.end_turn("It is on it.");
        (live, EventBus::new(64))
    }

    fn after(live: &mut Live, silence: Duration, bus: &EventBus) -> (AgentStatus, String) {
        let now = live.stirred + silence;
        live.notice_silence(now, bus);
        let activity = live.session.activity.clone().unwrap_or_default();
        (live.session.agent_status, activity)
    }

    #[test]
    fn a_subagent_nobody_hears_again_does_not_keep_the_session_working() {
        let (mut live, bus) = with_a_subagent_at_work();
        let almost = LONGEST_COMMAND - Duration::from_secs(1);
        assert_eq!(
            after(&mut live, almost, &bus),
            (AgentStatus::Working, "1 subagent is working".to_owned())
        );
        assert_eq!(
            after(&mut live, LONGEST_COMMAND, &bus),
            (AgentStatus::Idle, WENT_QUIET.to_owned())
        );
    }

    #[test]
    fn a_report_that_never_comes_is_not_awaited_for_long() {
        let (mut live, bus) = with_a_subagent_at_work();
        live.subagent_stopped(&Agent::Sub(A.to_owned()), &bus);
        assert_eq!(
            after(&mut live, Duration::from_secs(60), &bus),
            (AgentStatus::Working, REPORTED.to_owned())
        );
        assert_eq!(after(&mut live, REPORT_DUE, &bus).0, AgentStatus::Idle);
    }

    #[test]
    fn a_compaction_that_never_ends_gives_the_session_back() {
        let (mut live, bus) = with_a_subagent_at_work();
        live.crew.dismissed();
        live.end_turn("Renamed.");
        live.compacting(ON_COMMAND);
        assert_eq!(
            after(&mut live, REPORT_DUE, &bus),
            (AgentStatus::Working, COMPACTING.to_owned())
        );
        assert_eq!(
            after(&mut live, LONGEST_COMMAND, &bus),
            (AgentStatus::Idle, "Renamed.".to_owned())
        );
    }

    #[test]
    fn silence_ends_neither_a_turn_nor_a_question() {
        let (mut live, bus) = with_a_subagent_at_work();
        live.needs_you("The turn stopped");
        let long = LONGEST_COMMAND * 4;
        assert_eq!(after(&mut live, long, &bus).0, AgentStatus::NeedsYou);
        live.busy(&Agent::Main, "Thinking");
        assert_eq!(after(&mut live, long, &bus).0, AgentStatus::Working);
    }
}
