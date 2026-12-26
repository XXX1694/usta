mod nowhere;
mod ours;
mod subject;
mod view;

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::Arc;

use ade_core::{ProjectId, SessionChange, SessionId, TaskSession};
use ade_git::{FolderCommand, GitError, Watch};
use gpui_kit::{AppContext as _, Context, Task};
use tokio::sync::mpsc::unbounded_channel;

pub use self::nowhere::SentNowhere;
pub use self::subject::CommitWords;
pub use self::view::{GitView, Review};
use super::slots::Standing;
use super::{Change, Cockpit};
use crate::fault::{Doing, Fault, about_git};

pub(super) struct Tracked {
    pub(super) view: Option<Arc<GitView>>,
    pub(super) watch: Option<Watch>,
    pub(super) loading: bool,
    pub(super) stale: bool,
    pub(super) missing: bool,
    pub(super) fault: Option<Fault>,
    pub(super) first_head: Option<Option<String>>,
    pub(super) _listener: Task<()>,
}

#[derive(Default)]
pub(super) struct Gits {
    pub(super) roots: HashMap<PathBuf, Tracked>,
    ours: HashSet<PathBuf>,
    along: HashSet<PathBuf>,
    nowhere: nowhere::Nowhere,
}

impl Cockpit {
    pub fn git_of(&self, session: &TaskSession) -> Option<&Arc<GitView>> {
        self.gits
            .roots
            .get(&session.project_root)
            .filter(|_| !self.left_its_worktree(session))
            .and_then(|tracked| tracked.view.as_ref())
    }

    pub fn has_no_repository(&self, session: &TaskSession) -> bool {
        self.is_missing(&session.project_root)
    }

    pub fn is_reading_git_of(&self, session: &TaskSession) -> bool {
        self.gits
            .roots
            .get(&session.project_root)
            .is_some_and(|tracked| {
                let is_opening = tracked.watch.is_none() && !tracked.missing;
                tracked.view.is_none() && tracked.fault.is_none() && (tracked.loading || is_opening)
            })
    }

    pub fn fault_of_reading(&self, session: SessionId) -> Option<Fault> {
        let root = &self.state.session(session)?.project_root;
        self.gits.roots.get(root)?.fault.clone()
    }

    pub fn left_its_worktree(&self, session: &TaskSession) -> bool {
        match self.slot_standing(session) {
            Some(Standing::Own | Standing::Free) => false,
            Some(Standing::Elsewhere | Standing::Taken | Standing::Gone) => true,
            None => self.was_followed_in_its_folder(session),
        }
    }

    pub fn can_return_to_its_worktree(&self, session: &TaskSession) -> bool {
        match self.slot_standing(session) {
            Some(Standing::Taken | Standing::Gone) => false,
            Some(Standing::Own | Standing::Free | Standing::Elsewhere) => true,
            None => !self.was_followed_in_its_folder(session),
        }
    }

    fn was_followed_in_its_folder(&self, session: &TaskSession) -> bool {
        session.slot.is_some()
            && self.state.sessions().iter().any(|other| {
                other.id != session.id
                    && other.project_root == session.project_root
                    && other.created_at > session.created_at
            })
    }

    pub(super) fn follow_git(&mut self, changes: &[Change], cx: &mut Context<Self>) {
        let wanted: HashSet<PathBuf> = self
            .state
            .sessions()
            .iter()
            .filter(|session| self.shows_git_of(session))
            .map(|session| session.project_root.clone())
            .collect();
        let dropped: Vec<PathBuf> = self
            .gits
            .roots
            .keys()
            .filter(|root| !wanted.contains(*root))
            .cloned()
            .collect();
        if !dropped.is_empty() {
            self.look_for_collisions(cx);
        }
        for root in dropped {
            let watch = self
                .gits
                .roots
                .remove(&root)
                .and_then(|tracked| tracked.watch);
            cx.background_spawn(async move { drop(watch) }).detach();
        }
        for root in wanted {
            if !self.gits.roots.contains_key(&root) {
                self.track(root, cx);
            }
        }
        let touched: HashSet<PathBuf> = changes
            .iter()
            .filter_map(|change| match *change {
                Change::Session(id) => self.state.session(id),
                _ => None,
            })
            .map(|session| session.project_root.clone())
            .collect();
        for root in touched {
            if self.is_missing(&root) {
                self.track(root, cx);
            } else {
                self.publish_git(&root, cx);
            }
        }
    }

    pub(super) fn track_anew(&mut self, project: ProjectId, cx: &mut Context<Self>) {
        let roots: HashSet<PathBuf> = self
            .state
            .sessions()
            .iter()
            .filter(|session| session.project_id == Some(project))
            .map(|session| session.project_root.clone())
            .filter(|root| self.gits.roots.contains_key(root))
            .collect();
        for root in roots {
            self.track(root, cx);
        }
    }

    fn is_missing(&self, root: &Path) -> bool {
        self.gits
            .roots
            .get(root)
            .is_some_and(|tracked| tracked.missing)
    }

    fn shows_git_of(&self, session: &TaskSession) -> bool {
        (session.is_active() || self.is_in_use(session.id)) && !self.left_its_worktree(session)
    }

    fn has_its_own_changes(&self, session: &TaskSession) -> bool {
        let is_looked_at = || session.slot.is_some() || self.is_in_use(session.id);
        session.is_active() || session.was_let_go() && is_looked_at()
    }

    pub(super) fn track(&mut self, root: PathBuf, cx: &mut Context<Self>) {
        let (changed, mut changes) = unbounded_channel::<()>();
        let folder = root.clone();
        let opened = cx.background_spawn(async move {
            if !ade_git::is_repository(&folder) {
                return None;
            }
            let watch = ade_git::watch(&folder, move || {
                let _ = changed.send(());
            });
            Some(watch.map_err(|error| {
                tracing::warn!(kind = %error.in_short(), root = %folder.display(), "the folder is not watched for git changes");
            }))
        });
        let watched = root.clone();
        let listener = cx.spawn(async move |this, cx| {
            let Some(watch) = opened.await else {
                this.update(cx, |this, cx| {
                    if let Some(tracked) = this.gits.roots.get_mut(&watched) {
                        tracked.missing = true;
                        cx.notify();
                    }
                })
                .ok();
                return;
            };
            let kept = this.update(cx, |this, cx| {
                if let Some(tracked) = this.gits.roots.get_mut(&watched) {
                    tracked.watch = watch.ok();
                }
                this.refresh_git(&watched, cx);
            });
            if kept.is_err() {
                return;
            }
            while changes.recv().await.is_some() {
                while changes.try_recv().is_ok() {}
                let alive = this.update(cx, |this, cx| this.refresh_git(&watched, cx));
                if alive.is_err() {
                    return;
                }
            }
        });
        self.gits.roots.insert(
            root,
            Tracked {
                view: None,
                watch: None,
                loading: false,
                stale: false,
                missing: false,
                fault: None,
                first_head: None,
                _listener: listener,
            },
        );
    }

    pub fn refresh_git(&mut self, root: &Path, cx: &mut Context<Self>) {
        let Some(tracked) = self.gits.roots.get_mut(root) else {
            return;
        };
        if tracked.loading {
            tracked.stale = true;
            return;
        }
        tracked.loading = true;
        let reads = self.reading_of(root);
        let read = cx.background_spawn(async move { reads() });
        let root = root.to_owned();
        cx.spawn(async move |this, cx| {
            let read = read.await;
            this.update(cx, |this, cx| this.git_read(&root, read, cx))
                .ok();
        })
        .detach();
    }

    pub fn git_read(
        &mut self,
        root: &Path,
        read: Result<GitView, GitError>,
        cx: &mut Context<Self>,
    ) {
        let Some(tracked) = self.gits.roots.get_mut(root) else {
            return;
        };
        tracked.loading = false;
        let again = std::mem::take(&mut tracked.stale);
        if let Ok(view) = &read
            && !again
        {
            self.weigh_the_note(root, view);
        }
        let Some(tracked) = self.gits.roots.get_mut(root) else {
            return;
        };
        match read {
            Ok(view) => {
                tracked.fault = None;
                let files = view.files.len();
                let grew = tracked
                    .view
                    .as_ref()
                    .is_some_and(|known| files > known.files.len());
                if tracked.view.as_deref() != Some(&view) {
                    tracked.first_head.get_or_insert(view.snapshot.head.clone());
                    tracked.view = Some(Arc::new(view));
                    cx.notify();
                    self.read_the_proofs(root, cx);
                    self.looks_who_wrote_the_config(root, cx);
                }
                self.looks_what_was_sent_nowhere(root, cx);
                if grew {
                    self.files_were_added(root, cx);
                }
            }
            Err(error) => {
                tracing::warn!(kind = %error.in_short(), root = %root.display(), "git status could not be read");
                let doing = Doing {
                    root: root.to_owned(),
                    session: None,
                    action: None,
                };
                tracked.fault = Some(about_git(&error, &doing));
                if matches!(error, GitError::Untrusted(_)) {
                    tracked.view = None;
                }
                cx.notify();
            }
        }
        self.publish_git(root, cx);
        self.look_for_collisions(cx);
        if again {
            self.refresh_git(root, cx);
        }
    }

    pub(crate) fn trust_folder(
        &mut self,
        root: PathBuf,
        brings: Vec<FolderCommand>,
        cx: &mut Context<Self>,
    ) -> Task<()> {
        let kept = cx.background_spawn(async move { ade_git::trust(&root, &brings) });
        cx.spawn(async move |this, cx| {
            if let Err(error) = kept.await {
                tracing::warn!(kind = %error.in_short(), "the trust in a folder lasts only until Usta quits");
            }
            this.update(cx, |this, cx| this.opens_git_again(cx)).ok();
        })
    }

    pub(crate) fn forget_trust(&mut self, folder: PathBuf, cx: &mut Context<Self>) -> Task<bool> {
        let forgets = folder.clone();
        let forgotten = cx.background_spawn(async move { ade_git::forget_trust(&forgets) });
        cx.spawn(async move |this, cx| {
            if let Err(error) = forgotten.await {
                tracing::warn!(kind = ?error.kind(), "a trusted folder is not forgotten");
                return false;
            }
            this.update(cx, |this, cx| {
                let roots: Vec<PathBuf> = this.gits.roots.keys().cloned().collect();
                for root in roots {
                    this.refresh_git(&root, cx);
                }
                let project = this.state.project_at(&folder).map(|known| known.id);
                if let Some(project) = project {
                    this.review_worktrees(project, false, cx);
                }
            })
            .is_ok()
        })
    }

    fn opens_git_again(&mut self, cx: &mut Context<Self>) {
        let roots = self.gits.roots.iter();
        let closed: Vec<PathBuf> = roots
            .filter(|(_, tracked)| tracked.view.is_none())
            .map(|(root, _)| root.clone())
            .collect();
        for root in closed {
            self.track(root, cx);
        }
        let projects: Vec<ProjectId> = self.state.projects().iter().map(|known| known.id).collect();
        self.errand_is_done(cx);
        for project in projects {
            if self.worktrees(project).is_none() {
                self.review_worktrees(project, false, cx);
            }
        }
    }

    pub fn has_new_commits(&self, session: &TaskSession) -> bool {
        let tracked = self.gits.roots.get(&session.project_root);
        tracked.is_some_and(|tracked| {
            let now = tracked.view.as_ref().map(|view| &view.snapshot.head);
            now.is_some() && now != tracked.first_head.as_ref()
        })
    }

    fn publish_git(&mut self, root: &Path, cx: &mut Context<Self>) {
        let Some(view) = self
            .gits
            .roots
            .get(root)
            .and_then(|tracked| tracked.view.clone())
        else {
            return;
        };
        let branch = view.branch_label();
        let stat = view.stat();
        let behind: Vec<SessionId> = self
            .state
            .sessions()
            .iter()
            .filter(|session| session.project_root == root && self.has_its_own_changes(session))
            .filter(|session| !self.left_its_worktree(session))
            .map(|session| session.id)
            .collect();
        let seen = SessionChange::Git { branch, diff: stat };
        for id in behind {
            self.change(id, &seen, cx);
        }
    }

    pub(super) fn git_root_of(&self, session: SessionId) -> Option<PathBuf> {
        let session = self.state.session(session)?;
        self.git_of(session).map(|_| session.project_root.clone())
    }
}
