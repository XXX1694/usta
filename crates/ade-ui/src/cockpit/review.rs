mod perform;
mod stopping;

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use ade_core::SessionId;
use ade_git::{CommitId, FileDiff, Reverted, Side};
use gpui_kit::{AppContext as _, Context, Task, Window};

use super::at_work::GitWork;
use super::outlived::Mark;
use super::unsaved::ToSave;
use super::{Change, Cockpit, PanelTab};
use crate::fault::{Doing, Fault, about_git, ran_out_of_time};
use crate::terminals::PUSH_TAB;
use perform::perform;
use stopping::Running;
pub use stopping::RunsLong;

pub(crate) const PUSH_LINE: &str = "git push --set-upstream origin HEAD";
pub(crate) const FETCH_LINE: &str = "git fetch origin";

#[derive(Clone, Debug, PartialEq)]
pub enum GitAction {
    Stage(String),
    Unstage(String),
    RevertHunk {
        file: FileDiff,
        hunk: usize,
    },
    Discard(FileDiff),
    DiscardAll(Vec<FileDiff>),
    BeginBranch(String),
    Commit(String),
    Push,
    OpenPr,
    Get,
    GetTheBase(String),
    BringIn(Box<GitAction>),
    MergeHere(String),
    MeetTheBase(String),
    TakeASide {
        path: String,
        side: Side,
    },
    FinishTheMerge,
    GiveUpTheMerge,
    JoinIn(Box<GitAction>),
    SetServer(String),
    Introduce {
        name: String,
        email: String,
        then: Option<Box<GitAction>>,
    },
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct GitNote {
    pub text: String,
    pub undo: Option<Reverted>,
    pub fault: Option<Fault>,
    pub is_done: bool,
    pub says_more: bool,
    pub(super) mark: Option<Mark>,
}

impl GitNote {
    pub(super) fn said(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            ..Self::default()
        }
    }

    pub(super) fn done(text: impl Into<String>) -> Self {
        Self {
            is_done: true,
            ..Self::said(text)
        }
    }

    pub(super) fn of(fault: Fault) -> Self {
        Self {
            text: fault.headline().to_owned(),
            fault: Some(fault),
            ..Self::default()
        }
    }

    pub(super) fn only_tells(&self) -> bool {
        self.fault.is_none() && self.undo.is_none()
    }

    pub fn failed(&self) -> bool {
        self.fault.is_some()
    }
}

#[derive(Default)]
struct Done {
    note: Option<String>,
    open: Option<String>,
    undo: Option<Reverted>,
    committed: bool,
    is_whole: bool,
    says_more: bool,
    made: Option<CommitId>,
    edits: Option<PathBuf>,
}

impl Done {
    fn told(note: &str) -> Self {
        Self {
            note: Some(note.to_owned()),
            is_whole: true,
            ..Self::default()
        }
    }
}

#[derive(Default)]
pub(super) struct Reviews {
    pub(super) busy: Vec<(PathBuf, Option<GitWork>)>,
    pub(super) notes: Vec<(PathBuf, GitNote)>,
    drafts: Vec<(SessionId, String)>,
    pub(super) waits: HashMap<PathBuf, Task<()>>,
    pub(super) passing: HashMap<PathBuf, Task<()>>,
    running: HashMap<PathBuf, Running>,
}

impl Reviews {
    pub(super) fn says_it_anew(&mut self) {
        self.notes.retain(|(_, note)| !note.only_tells());
        for (_, note) in &mut self.notes {
            if let Some(fault) = &note.fault {
                note.text = fault.headline().to_owned();
            }
        }
    }

    pub(super) fn finish(&mut self, root: &Path, note: Option<GitNote>) {
        self.busy.retain(|(busy, _)| busy != root);
        self.notes.retain(|(noted, _)| noted != root);
        if let Some(note) = note {
            self.notes.push((root.to_owned(), note));
        }
    }
}

pub(super) fn shown_in(root: &Path, backup: &Path) -> String {
    backup
        .strip_prefix(root)
        .unwrap_or(backup)
        .display()
        .to_string()
}

impl Cockpit {
    pub fn git_note(&self, session: SessionId) -> Option<&GitNote> {
        let root = &self.state.session(session)?.project_root;
        self.reviews
            .notes
            .iter()
            .find(|(noted, _)| noted == root)
            .map(|(_, note)| note)
    }

    pub fn dismiss_git_note(&mut self, session: SessionId, cx: &mut Context<Self>) {
        if let Some(root) = self.state.session(session).map(|known| &known.project_root) {
            self.reviews.notes.retain(|(noted, _)| noted != root);
            cx.notify();
        }
    }

    pub fn git_act(
        &mut self,
        session: SessionId,
        action: GitAction,
        cx: &mut Context<Self>,
    ) -> bool {
        self.git_act_on_saved(session, action, None, cx)
    }

    pub(crate) fn git_act_on_saved(
        &mut self,
        session: SessionId,
        action: GitAction,
        saved: Option<ToSave>,
        cx: &mut Context<Self>,
    ) -> bool {
        if self.pretends(session, &action, cx) {
            return true;
        }
        let known = self.state.session(session);
        let seen = known.and_then(|session| self.git_of(session)).cloned();
        let (Some(root), Some(seen)) = (self.git_root_of(session), seen) else {
            return false;
        };
        if !self.begin_review(&root, action.work()) {
            return false;
        }
        let doing = Doing {
            root: root.clone(),
            session: Some(session),
            action: Some(action.clone()),
        };
        let is_its_own = self.has_work_to_commit(session);
        let limits = self.may_be_stopped(&root, action.work(), cx);
        let job = cx.background_spawn(async move {
            let Some(saved) = saved else {
                return perform(&doing, action, &seen, &limits);
            };
            let seen = saved.as_saved();
            let seen = seen.map_err(|error| Box::new(about_git(&error, &doing)))?;
            perform(&doing, action, &seen, &limits)
        });
        cx.spawn(async move |this, cx| {
            let mut done = job.await;
            if let Ok(done) = &mut done {
                done.made.take_if(|_| !is_its_own);
            }
            this.update(cx, |this, cx| this.git_done(session, &root, done, cx))
                .ok();
        })
        .detach();
        cx.notify();
        true
    }

    pub fn git_in_terminal(
        &mut self,
        session: SessionId,
        line: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(root) = self.git_root_of(session) else {
            return;
        };
        self.dismiss_git_note(session, cx);
        self.terminals.update(cx, |terminals, cx| {
            let tab = terminals.run_line(session, &root, PUSH_TAB, line, window, cx);
            terminals.select(session, tab, cx);
        });
        self.show_panel_of(session, PanelTab::Terminal, cx);
        self.types_in_the_terminal(session, window, cx);
    }

    pub(crate) fn errand_is_done(&mut self, cx: &mut Context<Self>) {
        self.reviews.notes.clear();
        self.forget_slot_problems();
        let roots: Vec<PathBuf> = self.gits.roots.keys().cloned().collect();
        for root in roots {
            self.refresh_git(&root, cx);
        }
        self.look_at_the_ground(cx);
        self.looks_for_a_way_in_again(cx);
        self.connections()
            .clone()
            .update(cx, |connections, cx| connections.forgets_the_lacks(cx));
        if let Some(shown) = self.shown_session() {
            self.look_at_the_pr_again(shown);
        }
        cx.notify();
    }

    fn git_done(
        &mut self,
        session: SessionId,
        root: &Path,
        done: Result<Done, Box<Fault>>,
        cx: &mut Context<Self>,
    ) {
        let stopped = self.reviews.stopped_by_hand(root);
        let note = match done {
            Ok(done) => {
                if let Some(made) = done.made {
                    self.commit_was_made(session, made, cx);
                }
                if done.committed {
                    cx.emit(Change::Committed(session));
                }
                if let Some(first) = done.edits {
                    self.open_at(first, None, cx);
                }
                if let Some(url) = &done.open {
                    cx.open_url(url);
                }
                if done.undo.is_some() {
                    self.a_person_reverted(session, cx);
                }
                done.note.map(|text| GitNote {
                    undo: done.undo,
                    is_done: done.is_whole,
                    says_more: done.says_more,
                    ..GitNote::said(text)
                })
            }
            Err(fault) if stopped.is_some() && ran_out_of_time(fault.name) => stopped,
            Err(fault) => {
                self.wait_until_it_passes(root, fault.passing.clone(), cx);
                Some(GitNote::of(*fault))
            }
        };
        self.finish_review(root, note, cx);
        self.refresh_git(root, cx);
        cx.notify();
    }

    pub fn offer_draft(&mut self, session: SessionId, text: String, cx: &mut Context<Self>) {
        if self.state.session(session).is_none() || text.trim().is_empty() {
            return;
        }
        self.reviews.drafts.push((session, text));
        cx.emit(Change::Draft(session));
    }

    pub fn take_drafts(&mut self) -> Vec<(SessionId, String)> {
        std::mem::take(&mut self.reviews.drafts)
    }
}

pub(super) fn sentence(text: &str) -> String {
    let mut letters = text.trim().chars();
    let Some(first) = letters.next() else {
        return String::new();
    };
    let body: String = first.to_uppercase().chain(letters).collect();
    if body.ends_with(['.', '!', '?']) {
        body
    } else {
        format!("{body}.")
    }
}
