mod work;

use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::sync::Arc;

use ade_core::{AgentKind, BusEvent, PermissionMode, ProjectId, SessionId, TaskSession};
use ade_git::{GitError, Slot};
use gpui_kit::{App, AppContext as _, Context, Window};

use self::work::Yard;
use super::Cockpit;
use super::review::GitNote;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SlotRow {
    pub slot: Slot,
    pub bytes: Option<u64>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Worktrees {
    pub repository: bool,
    pub base: Option<String>,
    pub slots: Vec<SlotRow>,
}

#[derive(Default)]
pub(super) struct Slots {
    home: Option<PathBuf>,
    known: HashMap<ProjectId, Arc<Worktrees>>,
    reading: HashSet<ProjectId>,
    preparing: Option<ProjectId>,
    problems: HashMap<ProjectId, String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SlotStart {
    pub project: ProjectId,
    pub agent: AgentKind,
    pub mode: PermissionMode,
    pub branch: String,
    pub setup: bool,
}

impl Cockpit {
    pub fn use_worktrees(&mut self, home: Option<PathBuf>) {
        self.slots.home = home;
    }

    pub fn worktrees(&self, project: ProjectId) -> Option<&Arc<Worktrees>> {
        self.slots.known.get(&project)
    }

    pub fn preparing_slot(&self) -> bool {
        self.slots.preparing.is_some()
    }

    pub fn slot_problem(&self, project: ProjectId) -> Option<&str> {
        self.slots.problems.get(&project).map(String::as_str)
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

    fn holders(&self, cx: &App) -> Vec<String> {
        let busy = self.terminals.read(cx).busy_sessions(cx);
        self.state
            .sessions()
            .iter()
            .filter(|session| session.is_active())
            .map(|session| session.id)
            .chain(busy)
            .map(|id| id.to_string())
            .collect()
    }

    pub fn review_worktrees(&mut self, project: ProjectId, measure: bool, cx: &mut Context<Self>) {
        let Some(yard) = self.yard(project) else {
            return;
        };
        if !self.slots.reading.insert(project) {
            return;
        }
        let in_use = self.holders(cx);
        let job = cx.background_spawn(async move { work::survey(&yard, &in_use, measure) });
        cx.spawn(async move |this, cx| {
            let found = job.await;
            this.update(cx, |this, cx| {
                this.slots.reading.remove(&project);
                match found {
                    Ok(found) => {
                        this.slots.known.insert(project, Arc::new(found));
                    }
                    Err(error) => {
                        this.slots.problems.insert(project, work::explain(&error));
                    }
                }
                cx.notify();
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
        let session = SessionId::new();
        let holder = session.to_string();
        let branch = wanted.branch.trim().to_owned();
        let in_use = self.holders(cx);
        let hooks = self.hooks.clone();
        let job = cx.background_spawn(async move {
            work::prepare(&yard, &holder, &branch, &in_use, hooks.as_ref())
        });
        cx.spawn_in(window, async move |this, cx| {
            let slot = job.await;
            this.update_in(cx, |this, window, cx| {
                this.slot_ready(session, wanted, slot, window, cx);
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
        slot: Result<Slot, GitError>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.slots.preparing = None;
        let slot = match slot {
            Ok(slot) => slot,
            Err(error) => {
                self.slots
                    .problems
                    .insert(wanted.project, work::explain(&error));
                cx.notify();
                return;
            }
        };
        if self.state.project(wanted.project).is_none() {
            cx.notify();
            return;
        }
        let mut session = TaskSession::new(super::commands::NEW_SESSION_TITLE, "", slot.path)
            .with_id(id)
            .with_project(wanted.project)
            .with_agent(wanted.agent)
            .with_permission_mode(wanted.mode)
            .with_slot(slot.index);
        session.branch = slot.branch;
        self.launch(session, window, cx);
        if wanted.setup {
            self.run_setup(id, window, cx);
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
        let holder = id.to_string();
        let hooks = self.hooks.clone();
        let job = cx.background_spawn(async move {
            work::reclaim(&yard, index, &holder, &branch, hooks.as_ref())
        });
        cx.spawn_in(window, async move |this, cx| {
            let slot = job.await;
            this.update_in(cx, |this, window, cx| {
                this.slots.preparing = None;
                match slot {
                    Ok(_) => {
                        this.resume_now(id, window, cx);
                    }
                    Err(error) => this.say_slot_is_gone(id, &error, cx),
                }
                this.review_worktrees(project, false, cx);
            })
            .ok();
        })
        .detach();
        cx.notify();
        true
    }

    fn say_slot_is_gone(&mut self, id: SessionId, error: &GitError, cx: &mut Context<Self>) {
        let Some(mut session) = self
            .state
            .session(id)
            .map(|known| TaskSession::clone(known))
        else {
            return;
        };
        session.activity = Some(format!("Not resumed: {}", work::explain(error)));
        session.touch();
        self.dispatch(BusEvent::Session(Arc::new(session)), cx);
    }

    pub fn can_merge_slot(&self, session: SessionId) -> bool {
        self.state.session(session).is_some_and(|session| {
            session.slot.is_some()
                && self
                    .git_of(session)
                    .is_some_and(|view| view.review() == super::Review::ReadyToMerge)
        })
    }

    pub fn merge_slot(&mut self, session: SessionId, cx: &mut Context<Self>) -> bool {
        let Some(known) = self.state.session(session) else {
            return false;
        };
        let (Some(project), Some(index)) = (known.project_id, known.slot) else {
            return false;
        };
        let slot_root = known.project_root.clone();
        self.merge_at(project, index, slot_root, false, cx)
    }

    pub fn merge_worktree(
        &mut self,
        project: ProjectId,
        index: u8,
        cx: &mut Context<Self>,
    ) -> bool {
        let listed = self.worktrees(project).and_then(|known| {
            known
                .slots
                .iter()
                .find(|row| row.slot.index == index)
                .map(|row| row.slot.path.clone())
        });
        match listed {
            Some(slot_root) => self.merge_at(project, index, slot_root, true, cx),
            None => false,
        }
    }

    fn merge_at(
        &mut self,
        project: ProjectId,
        index: u8,
        slot_root: PathBuf,
        from_the_list: bool,
        cx: &mut Context<Self>,
    ) -> bool {
        let Some(yard) = self.yard(project) else {
            return false;
        };
        if !self.begin_review(&slot_root) {
            return false;
        }
        let main_root = yard.root.clone();
        let job = cx.background_spawn(async move { work::merge(&yard, index) });
        cx.spawn(async move |this, cx| {
            let merged = job.await;
            this.update(cx, |this, cx| {
                let note = merged.unwrap_or_else(|error| GitNote {
                    text: work::explain(&error),
                    failed: true,
                });
                if from_the_list && note.failed {
                    this.slots.problems.insert(project, note.text.clone());
                } else if from_the_list {
                    this.slots.problems.remove(&project);
                }
                this.finish_review(&slot_root, Some(note));
                this.refresh_git(&slot_root, cx);
                this.refresh_git(&main_root, cx);
                this.review_worktrees(project, from_the_list, cx);
                cx.notify();
            })
            .ok();
        })
        .detach();
        cx.notify();
        true
    }

    pub fn tidy_worktrees(&mut self, project: ProjectId, cx: &mut Context<Self>) {
        let Some(yard) = self.yard(project) else {
            return;
        };
        let in_use = self.holders(cx);
        let job = cx.background_spawn(async move { work::tidy(&yard, &in_use) });
        cx.spawn(async move |this, cx| {
            let tidied = job.await;
            this.update(cx, |this, cx| {
                match tidied {
                    Ok(()) => {
                        this.slots.problems.remove(&project);
                    }
                    Err(error) => {
                        this.slots.problems.insert(project, work::explain(&error));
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
