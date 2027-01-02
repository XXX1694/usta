mod along;
mod arrival;
mod clearing;
mod forking;
mod merging;
mod pretended;
mod problem;
mod resuming;
mod setting_up;
mod surveys;
mod work;

use std::collections::{HashMap, HashSet, VecDeque};
use std::path::PathBuf;
use std::sync::Arc;

use ade_core::{AgentStatus, ProjectId, SessionId, TaskSession};
use ade_git::{CommitId, Holders, OnlyHere, Slot, TakenOut};
use ade_host::copies::{Named, Yard};
use gpui_kit::component::WindowExt as _;
use gpui_kit::{App, AppContext as _, Context, Window};

pub use self::along::Along;
use self::arrival::Vantage;
pub use self::clearing::LeftBehind;
pub use self::forking::{Fork, Forks};
use self::problem::{Problem, Refused, told};
use self::surveys::Surveys;
use self::work::explain;
use super::{Choices, Cockpit};
use crate::fault::Fault;
use crate::toasts;

fn has_answered_and_rests(session: &TaskSession) -> bool {
    let rests = matches!(
        session.agent_status,
        AgentStatus::Idle | AgentStatus::ReadyForReview
    );
    rests && !session.waits_for_subagents && session.turn_started_at.is_some()
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SlotRow {
    pub slot: Slot,
    pub bytes: Option<u64>,
    pub only_here: OnlyHere,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Worktrees {
    pub repository: bool,
    pub has_commits: bool,
    pub base: Option<String>,
    pub free_branch: Option<String>,
    pub slots: Vec<SlotRow>,
    pub taken_out: Vec<TakenOut>,
    pub stay: Vec<String>,
    pub is_listed: bool,
}

#[derive(Default)]
pub(super) struct Slots {
    home: Option<PathBuf>,
    known: HashMap<ProjectId, Arc<Worktrees>>,
    surveys: Surveys,
    coming: HashMap<ProjectId, SessionId>,
    preparing: Option<(ProjectId, SessionId)>,
    set_up_first: HashSet<SessionId>,
    in_line: VecDeque<(SessionId, Vantage)>,
    arriving: HashSet<SessionId>,
    problems: HashMap<ProjectId, Problem>,
    along: HashMap<SessionId, Along>,
    forking: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Standing {
    Own,
    Free,
    Elsewhere,
    Taken,
    Gone,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SlotStart {
    pub project: ProjectId,
    pub choices: Choices,
    pub branch: String,
    pub from: Option<CommitId>,
    pub setup: bool,
    pub task: Option<String>,
}

impl Cockpit {
    pub fn use_worktrees(&mut self, home: Option<PathBuf>) {
        self.slots.home = home;
    }

    pub(super) fn worktrees_home(&self) -> Option<PathBuf> {
        self.slots.home.clone()
    }

    pub fn worktrees(&self, project: ProjectId) -> Option<&Arc<Worktrees>> {
        self.slots.known.get(&project)
    }

    pub fn is_surveying(&self, project: ProjectId) -> bool {
        self.slots.surveys.is_under_way(project)
    }

    pub fn preparing_slot(&self) -> bool {
        self.slots.preparing.is_some()
    }

    pub fn comes_in_a_slot(&self) -> Option<SessionId> {
        self.slots.preparing.map(|(_, session)| session)
    }

    pub(super) fn yard(&self, project: ProjectId) -> Option<Yard> {
        let held = u8::try_from(self.state.ways().hold_in(project)).unwrap_or(u8::MAX);
        let own = self.setup(project);
        let own = own.map_or(ade_project::DEFAULT_SLOTS, |it| it.config.worktrees.slots);
        Some(Yard {
            root: self.state.project(project)?.root.clone(),
            home: self.slots.home.clone()?,
            limit: own.min(ade_git::MOST_FOR_A_PERSON).saturating_add(held),
            hooks: self.hooks.clone(),
            ports: self.lender(),
            bases: self.own_bases(project),
        })
    }

    fn holders(&self, cx: &App) -> Holders {
        let busy = self.terminals.read(cx).busy_sessions(cx);
        let in_use = self
            .state
            .sessions()
            .iter()
            .filter(|session| session.is_active())
            .map(|session| session.id)
            .chain(busy)
            .chain(self.slots.arriving.iter().copied())
            .chain(self.state.queue().keep_their_copies())
            .chain(self.state.ways().keep_their_copies())
            .map(|id| id.to_string())
            .collect();
        Holders::now(in_use).resting(self.only_answered())
    }

    fn only_answered(&self) -> Vec<String> {
        let sessions = self.state.sessions().iter();
        let answered = sessions.filter(|session| has_answered_and_rests(session));
        answered.map(|session| session.id.to_string()).collect()
    }

    pub fn slot_standing(&self, session: &TaskSession) -> Option<Standing> {
        let index = session.slot?;
        let known = self.worktrees(session.project_id?)?;
        let Some(row) = known.slots.iter().find(|row| row.slot.index == index) else {
            return Some(Standing::Gone);
        };
        let own = session.id.to_string();
        Some(match row.slot.holder.as_deref() {
            Some(holder) if holder == own => Standing::Own,
            Some(_) => Standing::Taken,
            None if row.slot.branch == session.branch => Standing::Free,
            None => Standing::Elsewhere,
        })
    }

    pub(super) fn review_its_worktree(&mut self, session: SessionId, cx: &mut Context<Self>) {
        let project = self
            .state
            .session(session)
            .filter(|session| session.slot.is_some())
            .and_then(|session| session.project_id);
        if let Some(project) = project {
            self.review_worktrees(project, false, cx);
        }
    }

    pub(super) fn session_to_come(&mut self, project: ProjectId) -> SessionId {
        *self.slots.coming.entry(project).or_default()
    }

    pub(super) fn takes_the_place_to_come(&mut self, project: ProjectId) -> SessionId {
        self.slots.coming.remove(&project).unwrap_or_default()
    }

    pub fn review_worktrees(&mut self, project: ProjectId, measure: bool, cx: &mut Context<Self>) {
        let Some(yard) = self.yard(project) else {
            return;
        };
        if !self.slots.surveys.begin(project, measure) {
            return;
        }
        let in_use = self.holders(cx);
        let coming = self.session_to_come(project);
        let problem = self.slots.problems.get(&project);
        let passing = problem.and_then(Problem::passing);
        let wants_room = problem.is_some_and(Problem::wants_room);
        let job = cx.background_spawn(async move {
            let has_passed = passing.is_some_and(|passing| passing.is_over());
            let found = work::survey(&yard, coming, &in_use, measure);
            let has_room = wants_room && work::has_room(&yard).unwrap_or_default();
            let found = found.map_err(|error| explain(&error, &yard, None));
            (found, has_room, has_passed)
        });
        cx.spawn(async move |this, cx| {
            let (found, has_room, has_passed) = job.await;
            this.update(cx, |this, cx| {
                let again = this.slots.surveys.end(project);
                match found {
                    Ok(found) => {
                        this.slots.problems.retain(|known, problem| {
                            *known != project || !problem.is_over(has_room, has_passed)
                        });
                        this.slots.known.insert(project, Arc::new(found));
                    }
                    Err(fault) => {
                        let problem = Problem::of_the_survey(*fault);
                        this.slots.problems.insert(project, problem);
                    }
                }
                this.follow_git(&[], cx);
                cx.notify();
                if let Some(measure) = again {
                    this.review_worktrees(project, measure, cx);
                }
            })
            .ok();
        })
        .detach();
    }

    pub fn start_in_slot(
        &mut self,
        wanted: SlotStart,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        let Some(yard) = self.yard(wanted.project) else {
            return false;
        };
        if self.slots.preparing.is_some() {
            return false;
        }
        self.slots.problems.remove(&wanted.project);
        let session = self.takes_the_place_to_come(wanted.project);
        self.slots.preparing = Some((wanted.project, session));
        self.slots.arriving.insert(session);
        let (branch, from) = (wanted.branch.trim().to_owned(), wanted.from);
        let task = wanted.task.clone().unwrap_or_default();
        let in_use = self.holders(cx);
        let vantage = self.vantage(window, cx);
        let job = cx.background_spawn(async move {
            let named = Named {
                branch: &branch,
                task: &task,
                offered: None,
            };
            let prepared = yard.prepares(session, (named, from), &in_use);
            prepared.map_err(|error| {
                let fault = explain(&error, &yard, None);
                Refused::by(&error, fault, &yard, &in_use)
            })
        });
        cx.spawn_in(window, async move |this, cx| {
            let equipped = job.await;
            this.update_in(cx, |this, window, cx| {
                let equipped =
                    equipped.map_err(|refused| this.names_who_only_answered(refused, cx));
                let slot = this.settle_slot(equipped, cx);
                this.slot_ready(session, wanted, slot, &vantage, window, cx);
                this.resume_the_next(window, cx);
            })
            .ok();
        })
        .detach();
        cx.notify();
        true
    }

    fn slot_ready(
        &mut self,
        id: SessionId,
        wanted: SlotStart,
        slot: Result<Slot, Box<Fault>>,
        vantage: &Vantage,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.slots.preparing = None;
        let slot = match slot {
            Ok(slot) => slot,
            Err(fault) => {
                if !window.has_active_dialog(cx) {
                    toasts::push(told(&fault), window, cx);
                }
                self.slots.arriving.remove(&id);
                self.slots.problems.insert(wanted.project, (*fault).into());
                cx.notify();
                return;
            }
        };
        if self.state.project(wanted.project).is_none() {
            self.slots.arriving.remove(&id);
            cx.notify();
            return;
        }
        let mut session = TaskSession::new(super::commands::NEW_SESSION_TITLE, "", &slot.path)
            .with_id(id)
            .with_project(wanted.project)
            .with_slot(slot.index);
        session.branch.clone_from(&slot.branch);
        if let Some(task) = &wanted.task {
            session.waits_with(task);
        }
        let front = self.has_not_moved(vantage, window, cx);
        self.launch(wanted.choices.apply(session), front, window, cx);
        self.slots.arriving.remove(&id);
        if wanted.setup && self.start_setup(id, window, cx) && wanted.task.is_some() {
            self.slots.set_up_first.insert(id);
        }
        self.looks_what_stayed(wanted.project, id, slot.left_out.clone(), cx);
        if let Some(task) = wanted.task.clone() {
            self.say_first(id, task, cx);
        }
        if front {
            self.focus_after_dialogs(id, window, cx);
        } else {
            let branch = slot.branch.unwrap_or(wanted.branch);
            self.say_it_started(id, branch, window, cx);
        }
        self.review_worktrees(wanted.project, false, cx);
    }

    pub fn save_slot_limit(&mut self, project: ProjectId, slots: u8, cx: &mut Context<Self>) {
        self.change_setup(
            project,
            move |place| {
                let mut config = place.config()?;
                config.worktrees.slots = slots;
                place.saves(&config)
            },
            cx,
        );
    }

    pub fn holder_title(&self, holder: &str) -> Option<&str> {
        self.state
            .sessions()
            .iter()
            .find(|session| session.id.to_string() == holder)
            .map(|session| session.title.as_str())
    }
}
