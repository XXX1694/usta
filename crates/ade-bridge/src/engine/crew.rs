use std::collections::BTreeMap;
use std::time::Duration;

use ade_core::{EventId, Line, TraceEvent, TraceKind};
use ade_words::Told;
use tokio::time::Instant;

use super::Live;
use crate::agent::Agent;
use crate::event::BackgroundTask;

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
pub(super) const MOST_KNOWN: usize = 256;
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

    pub(super) fn forget_the_oldest(&mut self) -> Vec<String> {
        if self.members.len() <= MOST_KNOWN + MOST_KNOWN / 4 {
            return Vec::new();
        }
        let mut resting: Vec<(Instant, String)> = self
            .members
            .iter()
            .filter(|(_, member)| member.duty == Duty::Off)
            .map(|(id, member)| (member.heard, id.clone()))
            .collect();
        resting.sort_unstable();
        resting.truncate(self.members.len() - MOST_KNOWN);
        let forgotten = resting.into_iter().map(|(_, id)| id);
        forgotten
            .inspect(|id| {
                self.members.remove(id);
            })
            .collect()
    }

    pub(super) fn knows(&self, id: &str) -> bool {
        self.members.contains_key(id)
    }

    pub(super) fn signature(&self, id: &str) -> (&str, Option<EventId>) {
        self.members.get(id).map_or((SUBAGENT, None), |member| {
            let kind = member.kind.as_str();
            let name = if kind.is_empty() { SUBAGENT } else { kind };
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

    pub(super) fn came_back(
        &mut self,
        id: &str,
        launch: EventId,
        kind: &str,
    ) -> Option<Option<EventId>> {
        let met = self.members.get(id).map(|member| member.group);
        if self
            .members
            .get(id)
            .is_some_and(|member| member.launch_known)
        {
            return None;
        }
        let is_news = !kind.is_empty() && kind != SUBAGENT && !self.has_a_kind(id);
        self.name(id, is_news.then_some(kind));
        let member = self.member(id);
        member.group = launch;
        member.launch_known = true;
        Some(met.filter(|made_up| *made_up != launch))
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
                _ if task.agent_type.is_empty() => SUBAGENT,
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
    pub(super) fn forget_those_who_left_long_ago(&mut self) {
        let gone = self.crew.forget_the_oldest();
        if gone.is_empty() {
            return;
        }
        let strangers = self.roster.strangers(|id| self.crew.knows(id));
        for id in gone.iter().chain(&strangers) {
            self.roster.forget(id);
        }
    }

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
mod tests;
