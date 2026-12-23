mod arrival;
mod merging;
mod problem;
mod surveys;
mod work;

use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::sync::Arc;

use ade_core::{BusEvent, ProjectId, SessionId, TaskSession};
use ade_git::{CommitId, Holders, Slot};
use gpui_kit::component::WindowExt as _;
use gpui_kit::{App, AppContext as _, Context, Window};

use self::arrival::Vantage;
use self::problem::{Problem, told};
use self::surveys::Surveys;
use self::work::{Yard, explain};
use super::{Choices, Cockpit};
use crate::fault::Fault;
use crate::toasts;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SlotRow {
    pub slot: Slot,
    pub bytes: Option<u64>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Worktrees {
    pub repository: bool,
    pub has_commits: bool,
    pub base: Option<String>,
    pub free_branch: Option<String>,
    pub slots: Vec<SlotRow>,
}

#[derive(Default)]
pub(super) struct Slots {
    home: Option<PathBuf>,
    known: HashMap<ProjectId, Arc<Worktrees>>,
    surveys: Surveys,
    coming: HashMap<ProjectId, SessionId>,
    preparing: Option<ProjectId>,
    arriving: HashSet<SessionId>,
    problems: HashMap<ProjectId, Problem>,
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

    fn yard(&self, project: ProjectId) -> Option<Yard> {
        Some(Yard {
            root: self.state.project(project)?.root.clone(),
            home: self.slots.home.clone()?,
            limit: self
                .setup(project)
                .map_or(ade_project::DEFAULT_SLOTS, |setup| {
                    setup.config.worktrees.slots
                }),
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
            .map(|id| id.to_string())
            .collect();
        Holders::now(in_use)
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

    pub fn review_worktrees(&mut self, project: ProjectId, measure: bool, cx: &mut Context<Self>) {
        let Some(yard) = self.yard(project) else {
            return;
        };
        if !self.slots.surveys.begin(project, measure) {
            return;
        }
        let in_use = self.holders(cx);
        let coming = *self.slots.coming.entry(project).or_default();
        let limit = yard.limit;
        let problem = self.slots.problems.get(&project);
        let passing = problem.and_then(Problem::passing);
        let job = cx.background_spawn(async move {
            let has_passed = passing.is_some_and(|passing| passing.is_over());
            let found = work::survey(&yard, coming, &in_use, measure);
            let found = found.map_err(|error| explain(&error, &yard, None));
            (found, has_passed)
        });
        cx.spawn(async move |this, cx| {
            let (found, has_passed) = job.await;
            this.update(cx, |this, cx| {
                let again = this.slots.surveys.end(project);
                match found {
                    Ok(found) => {
                        this.slots.problems.retain(|known, problem| {
                            *known != project || !problem.is_over(&found, limit, has_passed)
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
        self.slots.preparing = Some(wanted.project);
        self.slots.problems.remove(&wanted.project);
        let coming = self.slots.coming.remove(&wanted.project);
        let session = coming.unwrap_or_default();
        self.slots.arriving.insert(session);
        let (branch, from) = (wanted.branch.trim().to_owned(), wanted.from);
        let in_use = self.holders(cx);
        let hooks = self.hooks.clone();
        let vantage = self.vantage(window, cx);
        let job = cx.background_spawn(async move {
            work::prepare(&yard, session, (&branch, from), &in_use, hooks.as_ref())
                .map_err(|error| explain(&error, &yard, None))
        });
        cx.spawn_in(window, async move |this, cx| {
            let equipped = job.await;
            this.update_in(cx, |this, window, cx| {
                let slot = this.settle_slot(equipped, cx);
                this.slot_ready(session, wanted, slot, &vantage, window, cx);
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
        let front = self.has_not_moved(vantage, window, cx);
        self.launch(wanted.choices.apply(session), front, window, cx);
        self.slots.arriving.remove(&id);
        if wanted.setup {
            self.start_setup(id, window, cx);
        }
        if front {
            self.focus_after_dialogs(id, window, cx);
        } else {
            let branch = slot.branch.unwrap_or(wanted.branch);
            self.say_it_started(id, branch, window, cx);
        }
        self.review_worktrees(wanted.project, false, cx);
    }

    pub(super) fn resume_in_slot(
        &mut self,
        id: SessionId,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        let Some(session) = self.state.session(id) else {
            return false;
        };
        let (Some(project), Some(index), Some(branch)) =
            (session.project_id, session.slot, session.branch.clone())
        else {
            return false;
        };
        let Some(yard) = self.yard(project) else {
            return false;
        };
        if self.slots.preparing.is_some() {
            return false;
        }
        self.slots.preparing = Some(project);
        self.slots.arriving.insert(id);
        let holder = id.to_string();
        let hooks = self.hooks.clone();
        let title = session.title.clone();
        let vantage = self.vantage(window, cx);
        let job = cx.background_spawn(async move {
            work::reclaim(&yard, index, &holder, &branch, hooks.as_ref())
                .map_err(|error| explain(&error, &yard, Some(id)))
        });
        cx.spawn_in(window, async move |this, cx| {
            let equipped = job.await;
            this.update_in(cx, |this, window, cx| {
                let slot = this.settle_slot(equipped, cx);
                this.slots.preparing = None;
                match slot {
                    Ok(_) => {
                        let front = this.has_not_moved(&vantage, window, cx);
                        if this.resume_now(id, front, window, cx) && !front {
                            this.say_it_started(id, title, window, cx);
                        }
                    }
                    Err(fault) => {
                        toasts::push(told(&fault), window, cx);
                        this.say_slot_is_gone(id, &fault, cx);
                    }
                }
                this.slots.arriving.remove(&id);
                this.review_worktrees(project, false, cx);
            })
            .ok();
        })
        .detach();
        cx.notify();
        true
    }

    fn say_slot_is_gone(&mut self, id: SessionId, fault: &Fault, cx: &mut Context<Self>) {
        let Some(mut session) = self
            .state
            .session(id)
            .map(|known| TaskSession::clone(known))
        else {
            return;
        };
        session.activity = Some(format!("Not resumed. {}", fault.headline()));
        session.touch();
        self.dispatch(BusEvent::Session(Arc::new(session)), cx);
    }

    pub fn tidy_worktrees(&mut self, project: ProjectId, cx: &mut Context<Self>) {
        let Some(yard) = self.yard(project) else {
            return;
        };
        let in_use = self.holders(cx);
        let job = cx.background_spawn(async move {
            work::tidy(&yard, &in_use).map_err(|error| explain(&error, &yard, None))
        });
        cx.spawn(async move |this, cx| {
            let tidied = job.await;
            this.update(cx, |this, cx| {
                match tidied {
                    Ok(()) => {
                        this.slots.problems.remove(&project);
                    }
                    Err(fault) => {
                        this.slots.problems.insert(project, (*fault).into());
                    }
                }
                this.review_worktrees(project, true, cx);
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    pub fn save_slot_limit(&mut self, project: ProjectId, slots: u8, cx: &mut Context<Self>) {
        self.change_setup(
            project,
            move |place| {
                let mut config = place.config()?;
                config.worktrees.slots = slots;
                config.save(&place.root)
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
