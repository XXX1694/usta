use std::path::Path;
use std::time::Instant;

use ade_core::SessionId;
use ade_git::Limit;
use ade_words as say;
use gpui_kit::{App, Context};

use super::{GitNote, Reviews};
use crate::cockpit::Cockpit;
use crate::cockpit::at_work::GitWork;
use crate::motion::now;
use crate::tokens::waits;

#[derive(Clone)]
pub(super) struct Limits {
    pub(super) commit: Limit,
    pub(super) push: Limit,
}

impl Limits {
    pub(super) fn usual() -> Self {
        Self {
            commit: ade_git::commit_limit(),
            push: ade_git::push_limit(),
        }
    }

    fn end(&self) {
        self.commit.end();
        self.push.end();
    }
}

pub(super) struct Running {
    limits: Limits,
    work: GitWork,
    since: Instant,
    is_asked_to_stop: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RunsLong {
    pub work: GitWork,
    pub is_stopping: bool,
}

impl Reviews {
    pub(super) fn stopped_by_hand(&mut self, root: &Path) -> Option<GitNote> {
        let ran = self.running.remove(root)?;
        let told = match (ran.is_asked_to_stop, ran.work) {
            (false, _) => return None,
            (true, GitWork::Push) => say::git::push_stopped_by_hand(),
            (true, _) => say::git::commit_stopped_by_hand(),
        };
        Some(GitNote::said(told))
    }
}

impl Cockpit {
    pub(super) fn may_be_stopped(
        &mut self,
        root: &Path,
        work: Option<GitWork>,
        cx: &mut Context<Self>,
    ) -> Limits {
        let limits = Limits::usual();
        let Some(work) = work.filter(|work| matches!(work, GitWork::Commit | GitWork::Push)) else {
            return limits;
        };
        let running = Running {
            limits: limits.clone(),
            work,
            since: now(cx),
            is_asked_to_stop: false,
        };
        self.reviews.running.insert(root.to_owned(), running);
        cx.spawn(async move |this, cx| {
            let long = cx.background_executor().timer(waits::GIT_RUNS_LONG);
            long.await;
            this.update(cx, |_, cx| cx.notify()).ok();
        })
        .detach();
        limits
    }

    pub fn git_runs_long(&self, session: SessionId, cx: &App) -> Option<RunsLong> {
        let root = &self.state.session(session)?.project_root;
        self.runs_long_in(root, cx)
    }

    fn runs_long_in(&self, root: &Path, cx: &App) -> Option<RunsLong> {
        let running = self.reviews.running.get(root)?;
        let is_long = now(cx).duration_since(running.since) >= waits::GIT_RUNS_LONG;
        is_long.then_some(RunsLong {
            work: running.work,
            is_stopping: running.is_asked_to_stop,
        })
    }

    pub fn stop_git(&mut self, session: SessionId, cx: &mut Context<Self>) {
        let root = self.state.session(session).map(|known| &known.project_root);
        let running = root.and_then(|root| self.reviews.running.get_mut(root));
        if let Some(running) = running {
            running.is_asked_to_stop = true;
            running.limits.end();
            cx.notify();
        }
    }
}

#[cfg(test)]
mod tests;
