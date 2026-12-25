use std::collections::HashMap;
use std::path::{Path, PathBuf};

use ade_core::SessionId;
use ade_git::{Brought, CommitId, Committed, FileDiff, GitError, Reverted};
use gpui_kit::{AppContext as _, Context, Task, Window};

use super::outlived::Mark;
use super::{Change, Cockpit, GitView, PanelTab};
use crate::fault::{Doing, Fault, about_an_address, about_conflict, about_git, leads_nowhere};
use crate::terminals::PUSH_TAB;

const FALLBACK_BASE: &str = "main";
const HEAD: &str = "HEAD";
const HUNK_DISCARDED: &str = "Change discarded";
const FILE_DISCARDED: &str = "Changes discarded";
const PUSHED: &str = "Pushed";
const PUSHED_ELSEWHERE: &str = "Pushed. Open the pull request on your git host.";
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
    Commit(String),
    Push,
    OpenPr,
    BringIn(Box<GitAction>),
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
    busy: Vec<PathBuf>,
    pub(super) notes: Vec<(PathBuf, GitNote)>,
    drafts: Vec<(SessionId, String)>,
    pub(super) waits: HashMap<PathBuf, Task<()>>,
    pub(super) passing: HashMap<PathBuf, Task<()>>,
}

impl Reviews {
    pub(super) fn begin(&mut self, root: &Path) -> bool {
        if self.busy.iter().any(|busy| busy == root) {
            return false;
        }
        self.busy.push(root.to_owned());
        true
    }

    pub(super) fn finish(&mut self, root: &Path, note: Option<GitNote>) {
        self.busy.retain(|busy| busy != root);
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

fn perform(doing: &Doing, action: GitAction, seen: &GitView) -> Result<Done, Box<Fault>> {
    let doing = &Doing {
        action: Some(action.clone()),
        ..doing.clone()
    };
    let root = doing.root.as_path();
    let stopped = |error: GitError| Box::new(about_git(&error, doing));
    let quiet = |()| Done::default();
    let kept = |said: &str, reverted: Reverted| Done {
        note: Some(said.to_owned()),
        undo: Some(reverted),
        ..Done::default()
    };
    match action {
        GitAction::Stage(path) => ade_git::stage(root, &path).map(quiet).map_err(stopped),
        GitAction::Unstage(path) => ade_git::unstage(root, &path).map(quiet).map_err(stopped),
        GitAction::RevertHunk { file, hunk } => ade_git::revert_hunk(root, &file, hunk)
            .map(|reverted| kept(HUNK_DISCARDED, reverted))
            .map_err(stopped),
        GitAction::Discard(file) => ade_git::discard_file(root, &file)
            .map(|reverted| kept(FILE_DISCARDED, reverted))
            .map_err(stopped),
        GitAction::Commit(message) => ade_git::commit_seen(root, &message, seen.as_listed())
            .map(|done| Done {
                note: Some(told_of(&done)),
                committed: true,
                is_whole: done.left_out.is_empty(),
                made: ade_git::find_commit(root, HEAD).ok(),
                ..Done::default()
            })
            .map_err(stopped),
        GitAction::Push => ade_git::push(root)
            .map(|()| Done::told(PUSHED))
            .map_err(stopped),
        GitAction::OpenPr => {
            ade_git::push(root).map_err(stopped)?;
            let url = ade_git::compare_url(root, seen.base.as_deref().unwrap_or(FALLBACK_BASE))
                .map_err(stopped)?;
            Ok(Done {
                says_more: url.is_none(),
                open: url.clone(),
                ..Done::told(url.map_or(PUSHED_ELSEWHERE, |_| PUSHED))
            })
        }
        GitAction::BringIn(then) => go_on(
            ade_git::bring_in(root).map_err(stopped)?,
            "",
            *then,
            doing,
            seen,
        ),
        GitAction::JoinIn(then) => {
            let brought = ade_git::bring_in_a_stranger(root).map_err(stopped)?;
            go_on(brought, OF_ITS_OWN, *then, doing, seen)
        }
        GitAction::SetServer(address) => {
            let before = ade_git::set_origin(root, &address).map_err(stopped)?;
            perform(doing, GitAction::Push, seen).map_err(|fault| match doing.session {
                Some(session) if leads_nowhere(&fault) => {
                    if let Err(error) = ade_git::restore_origin(root, before.as_deref()) {
                        tracing::warn!(kind = %error.in_short(), "a wrong address of the server stays");
                    }
                    Box::new(about_an_address(address, session, *fault))
                }
                _ => fault,
            })
        }
        GitAction::Introduce { name, email, then } => {
            ade_git::introduce(root, &name, &email).map_err(stopped)?;
            match then {
                Some(then) => perform(doing, *then, seen),
                None => Ok(Done::default()),
            }
        }
    }
}

fn told_of(done: &Committed) -> String {
    let made = format!("Committed as {}", done.commit);
    match done.left_out.as_slice() {
        [] => made,
        [one] => format!("{made} without {one}, it changed since you looked"),
        many => format!(
            "{made} without {} files, they changed since you looked",
            many.len()
        ),
    }
}

const OF_ITS_OWN: &str = " (it has a history of its own, so allow unrelated histories)";

fn go_on(
    brought: Brought,
    remark: &str,
    then: GitAction,
    doing: &Doing,
    seen: &GitView,
) -> Result<Done, Box<Fault>> {
    let Brought::Conflicts(files) = brought else {
        return perform(doing, then, seen);
    };
    let here = ade_git::snapshot(&doing.root).ok();
    let branch = here.and_then(|seen| seen.branch).unwrap_or_default();
    let theirs = format!("origin/{branch}{remark}");
    Err(Box::new(about_conflict(&files, &theirs, doing)))
}

impl Cockpit {
    pub(super) fn begin_review(&mut self, root: &Path) -> bool {
        self.reviews.begin(root)
    }

    pub fn git_busy(&self, session: SessionId) -> bool {
        self.state
            .session(session)
            .is_some_and(|session| self.reviews.busy.contains(&session.project_root))
    }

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
        let known = self.state.session(session);
        let seen = known.and_then(|session| self.git_of(session)).cloned();
        let (Some(root), Some(seen)) = (self.git_root_of(session), seen) else {
            return false;
        };
        if !self.reviews.begin(&root) {
            return false;
        }
        let doing = Doing {
            root: root.clone(),
            session: Some(session),
            action: None,
        };
        let job = cx.background_spawn(async move { perform(&doing, action, &seen) });
        cx.spawn(async move |this, cx| {
            let done = job.await;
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
            terminals.focus_active(session, window, cx);
        });
        self.show_panel(PanelTab::Terminal, cx);
    }

    pub(crate) fn errand_is_done(&mut self, cx: &mut Context<Self>) {
        self.reviews.notes.clear();
        self.forget_slot_problems();
        let roots: Vec<PathBuf> = self.gits.roots.keys().cloned().collect();
        for root in roots {
            self.refresh_git(&root, cx);
        }
        self.look_at_the_ground(cx);
        cx.notify();
    }

    fn git_done(
        &mut self,
        session: SessionId,
        root: &Path,
        done: Result<Done, Box<Fault>>,
        cx: &mut Context<Self>,
    ) {
        let note = match done {
            Ok(done) => {
                if let Some(made) = done.made {
                    self.commit_was_made(session, made, cx);
                }
                if done.committed {
                    cx.emit(Change::Committed(session));
                }
                if let Some(url) = &done.open {
                    cx.open_url(url);
                }
                done.note.map(|text| GitNote {
                    undo: done.undo,
                    is_done: done.is_whole,
                    says_more: done.says_more,
                    ..GitNote::said(text)
                })
            }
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

    pub fn take_drafts(&mut self, session: SessionId) -> Vec<String> {
        let mut taken = Vec::new();
        self.reviews.drafts.retain(|(owner, text)| {
            if *owner == session {
                taken.push(text.clone());
            }
            *owner != session
        });
        taken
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
