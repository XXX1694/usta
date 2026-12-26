use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::sync::Arc;

use ade_core::{
    Cause, PlanSeen, PlanWindow, ProjectId, QueueReason, QueueRules, QueueStep, QueuedTask,
    SessionId, TaskAfter, TaskPlace, TaskSession, began_its_copy,
};
use chrono::{DateTime, TimeDelta, Utc};

const MOST_ASKED: usize = 6;
const MOST_COPIES: usize = 12;
const LEAST_SPACE: u64 = 15 * 1024 * 1024 * 1024;
const TOO_LATE: TimeDelta = TimeDelta::hours(4);
const KNOWN_FOR: TimeDelta = TimeDelta::minutes(30);
const WHOLE: u8 = 100;

pub(crate) struct Ground<'a> {
    pub(crate) tasks: &'a [QueuedTask],
    pub(crate) rules: &'a QueueRules,
    pub(crate) plan: &'a [PlanSeen],
    pub(crate) plan_is_told: bool,
    pub(crate) busy: &'a HashSet<PathBuf>,
    pub(crate) roots: &'a HashMap<ProjectId, PathBuf>,
    pub(crate) copies: &'a HashMap<ProjectId, usize>,
    pub(crate) sessions: &'a HashMap<SessionId, Arc<TaskSession>>,
    pub(crate) free_space: Option<u64>,
    pub(crate) battery_is_low: bool,
    pub(crate) is_offline: bool,
    pub(crate) now: DateTime<Utc>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Look {
    Goes,
    Waits(QueueReason),
    Never,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Plan {
    Allows,
    IsNotKnown,
    IsKept(Option<DateTime<Utc>>),
}

impl Ground<'_> {
    fn count(&self, is_so: impl Fn(QueueStep) -> bool) -> usize {
        self.tasks.iter().filter(|task| is_so(task.step)).count()
    }

    pub(crate) fn has_a_place(&self) -> bool {
        self.count(QueueStep::holds_a_place) < usize::from(self.rules.at_once)
    }

    pub(crate) fn plan_for(&self, task: &QueuedTask) -> Plan {
        if !self.plan_is_told || !self.rules.keeps_the_reserve(self.now) {
            return Plan::Allows;
        }
        let is_about = |window: &PlanWindow| match window {
            PlanWindow::FiveHour | PlanWindow::Weekly => true,
            PlanWindow::Model(name) => name.eq_ignore_ascii_case(task.model.alias()),
        };
        let mut known = self.plan.iter().filter(|seen| is_about(&seen.window));
        let line = WHOLE.saturating_sub(self.rules.reserve);
        let reached = known.clone().filter(|seen| seen.used_at(self.now) >= line);
        let resets: Vec<_> = reached.map(|seen| seen.resets_at).collect();
        if !resets.is_empty() {
            return Plan::IsKept(resets.into_iter().max().flatten());
        }
        let is_of_now = |seen: &PlanSeen| {
            let was_reset = seen.resets_at.is_some_and(|reset| reset <= self.now);
            !was_reset && self.now - seen.seen_at <= KNOWN_FOR
        };
        match known.any(is_of_now) {
            true => Plan::Allows,
            false => Plan::IsNotKnown,
        }
    }

    fn after(&self, task: &QueuedTask) -> Look {
        match task.after {
            TaskAfter::Now => Look::Goes,
            TaskAfter::Time(at) if self.now < at => Look::Waits(QueueReason::AfterTime(at)),
            TaskAfter::Time(at) if self.now - at > TOO_LATE => Look::Waits(QueueReason::Late),
            TaskAfter::Time(_) => Look::Goes,
            TaskAfter::Task(id, rule) => {
                let before = self.tasks.iter().find(|other| other.id == id);
                match before.map(|before| before.step) {
                    Some(step) if rule.is_met_by(step) => Look::Goes,
                    Some(step) if !step.is_over() => Look::Waits(QueueReason::AfterTask(id)),
                    _ => Look::Never,
                }
            }
        }
    }

    fn shares_its_folder(&self, task: &QueuedTask, other: &QueuedTask) -> bool {
        let one = began_its_copy(task, self.tasks);
        let two = began_its_copy(other, self.tasks);
        let are_in_the_main = one.place == TaskPlace::Main && two.place == TaskPlace::Main;
        one.id == two.id || are_in_the_main && one.project_id == two.project_id
    }

    fn neighbours<'b>(&'b self, task: &'b QueuedTask) -> impl Iterator<Item = &'b QueuedTask> {
        let others = self.tasks.iter().filter(move |other| other.id != task.id);
        others.filter(move |other| self.shares_its_folder(task, other))
    }

    fn is_held_by_a_task(&self, task: &QueuedTask) -> bool {
        self.neighbours(task).any(|other| {
            let is_its_owner = task.place == TaskPlace::SameCopy(other.id);
            other.step.holds_its_folder() || is_its_owner && !other.step.is_over()
        })
    }

    fn is_held_by_the_person(&self, task: &QueuedTask) -> bool {
        let there = self.neighbours(task);
        let sessions = there.filter_map(|other| self.sessions.get(&other.session_id?));
        let mut folders = sessions.map(|session| &session.project_root);
        let is_in_the_main = began_its_copy(task, self.tasks).place == TaskPlace::Main;
        let root = self.roots.get(&task.project_id);
        let root = root.filter(|_| is_in_the_main);
        root.is_some_and(|root| self.busy.contains(root))
            || folders.any(|folder| self.busy.contains(folder))
    }

    fn room_of(&self, task: &QueuedTask) -> Option<QueueReason> {
        let copies = self.copies.get(&task.project_id).copied();
        match task.place {
            TaskPlace::SameCopy(owner) if self.is_held_by_a_task(task) => {
                Some(QueueReason::AfterTask(owner))
            }
            TaskPlace::Main | TaskPlace::SameCopy(_) => {
                let is_busy = self.is_held_by_a_task(task) || self.is_held_by_the_person(task);
                is_busy.then_some(QueueReason::FolderBusy)
            }
            TaskPlace::NewCopy => {
                let is_full = copies.unwrap_or_default() >= MOST_COPIES;
                let is_tight = self.free_space.is_some_and(|free| free < LEAST_SPACE);
                (is_full || is_tight).then_some(QueueReason::NoSpace)
            }
        }
    }

    pub(crate) fn looks_at(&self, task: &QueuedTask) -> Look {
        let after = self.after(task);
        if after != Look::Goes {
            return after;
        }
        let waits = |why| Look::Waits(why);
        if task.reason == Some(QueueReason::HostWasDown) {
            return waits(QueueReason::HostWasDown);
        }
        if self.rules.paused {
            return waits(QueueReason::Paused);
        }
        if self.battery_is_low {
            return waits(QueueReason::Battery);
        }
        if self.is_offline {
            return waits(QueueReason::Fault(Cause::Offline));
        }
        if self.count(|step| step == QueueStep::Asked) >= MOST_ASKED {
            return waits(QueueReason::AskedMany);
        }
        if !self.has_a_place() {
            return waits(QueueReason::Places);
        }
        if let Some(why) = self.room_of(task) {
            return waits(why);
        }
        match self.may_go(task) {
            true => Look::Goes,
            false => waits(QueueReason::Reserve),
        }
    }

    pub(crate) fn may_go_on(&self, task: &QueuedTask) -> bool {
        !self.battery_is_low && self.has_a_place() && self.may_go(task)
    }

    fn may_go(&self, task: &QueuedTask) -> bool {
        match self.plan_for(task) {
            Plan::Allows => true,
            Plan::IsNotKnown => self.count(QueueStep::holds_a_place) == 0,
            Plan::IsKept(_) => false,
        }
    }
}

#[cfg(test)]
mod tests;
