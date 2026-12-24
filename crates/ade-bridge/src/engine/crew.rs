use std::collections::BTreeMap;
use std::time::Duration;

use ade_core::{EventId, Line, TraceEvent, TraceKind};
use ade_words::Told;
use tokio::time::Instant;

use super::Live;
use crate::agent::Agent;
use crate::event::BackgroundTask;

const UNNAMED: &str = "subagent";
const SUBAGENT: &str = "subagent";
const WORKFLOW: &str = "workflow";
const TEAMMATE: &str = "teammate";
const NO_AGENTS: [&str; 4] = ["shell", "monitor", "cloud session", "MCP task"];
const COMMANDS: [&str; 2] = ["shell", "monitor"];
const IDLE: &str = "idle";
const FINISHED: [&str; 17] = [
    "completed",
    "complete",
    "done",
    "finished",
    "succeeded",
    "success",
    "failed",
    "error",
    "errored",
    "killed",
    "stopped",
    "cancelled",
    "canceled",
    "aborted",
    "terminated",
    "exited",
    "timed_out",
];
const TEAMMATE_AWAY: Duration = Duration::from_secs(15 * 60);
const SILENT_FOR: Duration = Duration::from_secs(5 * 60);

fn may_change_the_project(task: &BackgroundTask) -> bool {
    let status = task.status.to_lowercase();
    let kind = task.kind.as_str();
    let is_an_agent = matches!(kind, SUBAGENT | WORKFLOW | TEAMMATE)
        || !(NO_AGENTS.contains(&kind) || task.agent_type.is_empty());
    let rests = kind == TEAMMATE && status == IDLE;
    is_an_agent && !rests && !FINISHED.contains(&status.as_str())
}

pub(super) fn commands_among(tasks: &[BackgroundTask]) -> usize {
    let runs = |task: &&BackgroundTask| {
        COMMANDS.contains(&task.kind.as_str())
            && !FINISHED.contains(&task.status.to_lowercase().as_str())
    };
    tasks.iter().filter(runs).count()
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Duty {
    Off,
    WithTheTurn,
    Background,
}

#[derive(Debug)]
struct Member {
    kind: String,
    group: EventId,
    launch_known: bool,
    duty: Duty,
    heard: Instant,
}

impl Member {
    fn new() -> Self {
        Self {
            kind: String::new(),
            group: EventId::new(),
            launch_known: false,
            duty: Duty::Off,
            heard: Instant::now(),
        }
    }
}

#[derive(Debug, Default)]
pub(super) struct Crew {
    members: BTreeMap<String, Member>,
}

impl Crew {
    fn member(&mut self, id: &str) -> &mut Member {
        self.members
            .entry(id.to_owned())
            .or_insert_with(Member::new)
    }

    pub(super) fn meet(&mut self, id: &str, kind: Option<&str>) {
        self.member(id).heard = Instant::now();
        self.name(id, kind);
    }

    fn name(&mut self, id: &str, kind: Option<&str>) {
        let member = self.member(id);
        if let Some(kind) = kind.filter(|kind| !kind.is_empty()) {
            kind.clone_into(&mut member.kind);
        }
    }

    pub(super) fn knows(&self, id: &str) -> bool {
        self.members.contains_key(id)
    }

    pub(super) fn signature(&self, id: &str) -> (&str, Option<EventId>) {
        self.members.get(id).map_or((UNNAMED, None), |member| {
            let kind = member.kind.as_str();
            let name = if kind.is_empty() { UNNAMED } else { kind };
            (name, Some(member.group))
        })
    }

    pub(super) fn launched(&mut self, id: &str, launch: EventId, background: bool) {
        let member = self.member(id);
        member.group = launch;
        member.launch_known = true;
        if background {
            member.duty = Duty::Background;
        }
    }

    pub(super) fn launched_by_one_of(&mut self, id: &str, open: &[EventId]) {
        let taken = |launch: &EventId| {
            self.members
                .values()
                .any(|member| member.launch_known && member.group == *launch)
        };
        let free: Vec<EventId> = open.iter().copied().filter(|it| !taken(it)).collect();
        if let [only] = free.as_slice()
            && !self.member(id).launch_known
        {
            self.launched(id, *only, false);
        }
    }

    pub(super) fn works(&mut self, id: &str) {
        if let Some(member) = self.members.get_mut(id)
            && member.duty == Duty::Off
            && !member.kind.is_empty()
        {
            member.duty = Duty::WithTheTurn;
        }
    }

    pub(super) fn woken(&mut self, id: &str) {
        self.member(id).duty = Duty::Background;
    }

    pub(super) fn is_on_duty(&self, id: &str) -> bool {
        let member = self.members.get(id);
        member.is_some_and(|member| member.duty != Duty::Off)
    }

    pub(super) fn has_a_kind(&self, id: &str) -> bool {
        let member = self.members.get(id);
        member.is_some_and(|member| !member.kind.is_empty())
    }

    pub(super) fn left(&mut self, id: &str) -> bool {
        self.members.get_mut(id).is_some_and(|member| {
            let worked = member.duty != Duty::Off;
            member.duty = Duty::Off;
            worked
        })
    }

    fn is_away(&self, task: &BackgroundTask, now: Instant) -> bool {
        task.kind == TEAMMATE
            && self
                .members
                .get(&task.id)
                .is_some_and(|member| now.saturating_duration_since(member.heard) >= TEAMMATE_AWAY)
    }

    pub(super) fn listed(&mut self, tasks: &[BackgroundTask], asking: &[Agent]) -> Vec<Agent> {
        self.listed_at(Instant::now(), tasks, asking)
    }

    fn listed_at(
        &mut self,
        now: Instant,
        tasks: &[BackgroundTask],
        asking: &[Agent],
    ) -> Vec<Agent> {
        let alive: Vec<&BackgroundTask> = tasks
            .iter()
            .filter(|task| may_change_the_project(task) && !self.is_away(task, now))
            .collect();
        for task in &alive {
            let kind = match task.kind.as_str() {
                WORKFLOW => WORKFLOW,
                _ if task.agent_type.is_empty() => UNNAMED,
                _ => task.agent_type.as_str(),
            };
            self.name(&task.id, Some(kind));
            self.member(&task.id).duty = Duty::Background;
        }
        self.dismiss(|id, _| {
            alive.iter().any(|task| task.id == id)
                || asking
                    .iter()
                    .any(|agent| matches!(agent, Agent::Sub(asking) if asking == id))
        })
    }

    pub(super) fn turn_interrupted(&mut self) -> Vec<Agent> {
        self.dismiss(|_, duty| duty == Duty::Background)
    }

    pub(super) fn dismissed(&mut self) -> Vec<Agent> {
        self.dismiss(|_, _| false)
    }

    fn dismiss(&mut self, stays: impl Fn(&str, Duty) -> bool) -> Vec<Agent> {
        self.members
            .iter_mut()
            .filter(|(id, member)| member.duty != Duty::Off && !stays(id, member.duty))
            .map(|(id, member)| {
                member.duty = Duty::Off;
                Agent::Sub(id.clone())
            })
            .collect()
    }

    pub(super) fn at_work(&self, but: Option<&Agent>) -> Vec<String> {
        self.members
            .iter()
            .filter(|(_, member)| member.duty != Duty::Off)
            .filter(|(id, _)| !matches!(but, Some(Agent::Sub(me)) if me == *id))
            .map(|(id, _)| self.signature(id).0.to_owned())
            .collect()
    }

    pub(super) fn silent(&self, now: Instant) -> Vec<(String, String, u64)> {
        self.members
            .iter()
            .filter(|(_, member)| member.duty != Duty::Off && member.kind != TEAMMATE)
            .map(|(id, member)| (id, now.saturating_duration_since(member.heard)))
            .filter(|(_, silence)| *silence >= SILENT_FOR)
            .map(|(id, _)| {
                let name = self.signature(id).0.to_owned();
                (id.clone(), name, SILENT_FOR.as_secs() / 60)
            })
            .collect()
    }

    pub(super) fn line(&self) -> Option<Line> {
        let working = || {
            self.members
                .values()
                .filter(|member| member.duty != Duty::Off)
        };
        match working().filter(|member| member.kind != WORKFLOW).count() {
            0 => working().next().map(|_| Told::WorkflowWorking.into()),
            n => Some(Told::SubagentsWorking { n }.into()),
        }
    }
}

impl Live {
    pub(super) fn trace_by(
        &self,
        by: &Agent,
        kind: TraceKind,
        summary: impl Into<Line>,
    ) -> TraceEvent {
        let mut event = self.trace(kind, summary);
        if let Agent::Sub(id) = by {
            let (name, launch) = self.crew.signature(id);
            name.clone_into(&mut event.agent);
            event.parent_id = launch;
            event.agent_id = Some(id.clone());
        }
        event
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn task(id: &str, kind: &str) -> BackgroundTask {
        BackgroundTask {
            id: id.to_owned(),
            kind: kind.to_owned(),
            status: "running".to_owned(),
            agent_type: "Explore".to_owned(),
        }
    }

    #[test]
    fn the_list_of_a_stop_is_the_truth_about_who_works() {
        let mut crew = Crew::default();
        for id in ["a", "b", "c"] {
            crew.meet(id, Some("Explore"));
            crew.works(id);
        }
        let asking = [Agent::Sub("c".to_owned())];
        let vanished = crew.listed(&[task("a", SUBAGENT), task("sh", "shell")], &asking);
        assert_eq!(vanished, [Agent::Sub("b".to_owned())]);
        assert_eq!(
            crew.line().as_ref().map(Line::text),
            Some("2 subagents working")
        );
        assert!(!crew.knows("sh"));
        crew.listed(&[task("w", WORKFLOW)], &[]);
        assert_eq!(
            crew.line().as_ref().map(Line::text),
            Some("Workflow working")
        );
        crew.listed(&[], &[]);
        assert_eq!(crew.line(), None);
    }

    #[test]
    fn a_teammate_nobody_hears_does_not_keep_the_session_at_work_for_ever() {
        let mut crew = Crew::default();
        let team = [task("t", TEAMMATE), task("s", SUBAGENT)];
        crew.listed(&team, &[]);
        assert_eq!(
            crew.line().as_ref().map(Line::text),
            Some("2 subagents working")
        );

        let later = Instant::now() + TEAMMATE_AWAY;
        crew.listed_at(later, &team, &[]);
        assert_eq!(
            crew.line().as_ref().map(Line::text),
            Some("1 subagent working")
        );

        crew.member("t").heard = later;
        crew.listed_at(later, &team, &[]);
        assert_eq!(
            crew.line().as_ref().map(Line::text),
            Some("2 subagents working")
        );
    }

    #[test]
    fn a_subagent_that_sends_nothing_for_long_is_named() {
        let mut crew = Crew::default();
        crew.meet("a", Some("implementer"));
        crew.works("a");
        assert!(crew.silent(Instant::now()).is_empty());
        let later = Instant::now() + SILENT_FOR;
        let named = ("a".to_owned(), "implementer".to_owned(), 5);
        assert_eq!(crew.silent(later), [named]);
        crew.left("a");
        assert!(crew.silent(later).is_empty());
    }

    #[test]
    fn an_interrupt_takes_only_those_the_turn_was_waiting_for() {
        let mut crew = Crew::default();
        crew.meet("waited", Some("Explore"));
        crew.works("waited");
        crew.meet("apart", Some("Explore"));
        crew.launched("apart", EventId::new(), true);
        assert_eq!(crew.turn_interrupted(), [Agent::Sub("waited".to_owned())]);
        assert_eq!(
            crew.line().as_ref().map(Line::text),
            Some("1 subagent working")
        );
    }

    #[test]
    fn a_subagent_is_tied_to_a_launch_only_when_it_can_be_no_other() {
        let mut crew = Crew::default();
        let (first, second) = (EventId::new(), EventId::new());
        for id in ["a", "b"] {
            crew.meet(id, Some("Explore"));
        }
        crew.launched_by_one_of("a", &[first, second]);
        let own = crew.signature("a").1;
        assert!(own != Some(first) && own != Some(second));
        crew.launched_by_one_of("a", &[first]);
        assert_eq!(crew.signature("a"), ("Explore", Some(first)));
        crew.launched_by_one_of("b", &[first, second]);
        assert_eq!(crew.signature("b"), ("Explore", Some(second)));
    }

    #[test]
    fn a_helper_of_claude_code_itself_is_not_counted() {
        let mut crew = Crew::default();
        crew.meet("own", Some(""));
        crew.works("own");
        assert_eq!(crew.line(), None);
        assert!(!crew.left("own"));
        assert_eq!(crew.signature("own").0, UNNAMED);
    }
}
