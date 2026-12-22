use std::path::{Path, PathBuf};

use ade_core::SessionId;
use ade_git::{FileDiff, GitError, Reverted};
use gpui_kit::{AppContext as _, Context};

use super::{Change, Cockpit};

const FALLBACK_BASE: &str = "main";
const HUNK_DISCARDED: &str = "Change discarded";
const FILE_DISCARDED: &str = "Changes discarded";

#[derive(Clone, Debug)]
pub enum GitAction {
    Stage(String),
    Unstage(String),
    RevertHunk { file: FileDiff, hunk: usize },
    Discard(FileDiff),
    Commit(String),
    OpenPr,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GitNote {
    pub text: String,
    pub failed: bool,
    pub undo: Option<Reverted>,
}

#[derive(Default)]
struct Done {
    note: Option<String>,
    open: Option<String>,
    undo: Option<Reverted>,
    committed: bool,
}

#[derive(Default)]
pub(super) struct Reviews {
    busy: Vec<PathBuf>,
    notes: Vec<(PathBuf, GitNote)>,
    drafts: Vec<(SessionId, String)>,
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

fn perform(root: &Path, action: GitAction, base: Option<&str>) -> Result<Done, GitError> {
    let quiet = |()| Done::default();
    let kept = |said: &str, reverted: Reverted| Done {
        note: Some(said.to_owned()),
        undo: Some(reverted),
        ..Done::default()
    };
    match action {
        GitAction::Stage(path) => ade_git::stage(root, &path).map(quiet),
        GitAction::Unstage(path) => ade_git::unstage(root, &path).map(quiet),
        GitAction::RevertHunk { file, hunk } => {
            ade_git::revert_hunk(root, &file, hunk).map(|reverted| kept(HUNK_DISCARDED, reverted))
        }
        GitAction::Discard(file) => {
            ade_git::discard_file(root, &file).map(|reverted| kept(FILE_DISCARDED, reverted))
        }
        GitAction::Commit(message) => ade_git::commit(root, &message).map(|commit| Done {
            note: Some(format!("Committed as {commit}")),
            committed: true,
            ..Done::default()
        }),
        GitAction::OpenPr => {
            ade_git::push(root)?;
            let url = ade_git::compare_url(root, base.unwrap_or(FALLBACK_BASE))?;
            let note = match url {
                Some(_) => "Pushed",
                None => "Pushed. Open the pull request on your git host.",
            };
            Ok(Done {
                note: Some(note.to_owned()),
                open: url,
                ..Done::default()
            })
        }
    }
}

impl Cockpit {
    pub(super) fn begin_review(&mut self, root: &Path) -> bool {
        self.reviews.begin(root)
    }

    pub(super) fn finish_review(&mut self, root: &Path, note: Option<GitNote>) {
        self.reviews.finish(root, note);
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
        let Some(root) = self.git_root_of(session) else {
            return false;
        };
        if !self.reviews.begin(&root) {
            return false;
        }
        let base = self
            .state
            .session(session)
            .and_then(|session| self.git_of(session))
            .and_then(|view| view.base.clone());
        let folder = root.clone();
        let job = cx.background_spawn(async move { perform(&folder, action, base.as_deref()) });
        cx.spawn(async move |this, cx| {
            let done = job.await;
            this.update(cx, |this, cx| this.git_done(session, &root, done, cx))
                .ok();
        })
        .detach();
        cx.notify();
        true
    }

    fn git_done(
        &mut self,
        session: SessionId,
        root: &Path,
        done: Result<Done, GitError>,
        cx: &mut Context<Self>,
    ) {
        let note = match done {
            Ok(done) => {
                if done.committed {
                    cx.emit(Change::Committed(session));
                }
                if let Some(url) = &done.open {
                    cx.open_url(url);
                }
                done.note.map(|text| GitNote {
                    text,
                    failed: false,
                    undo: done.undo,
                })
            }
            Err(error) => Some(GitNote {
                text: sentence(&error.to_string()),
                failed: true,
                undo: None,
            }),
        };
        self.reviews.finish(root, note);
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
