use std::sync::Arc;

use ade_core::{BusEvent, BusRecv, GitCommand, ProjectId, SessionId, Store, StoreAsk};
use ade_git::CommitId;
use gpui_kit::{AppContext as _, Context};

use super::Cockpit;

const REMEMBERED: usize = 400;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ReadCommit {
    pub project: ProjectId,
    pub id: CommitId,
}

#[derive(Default)]
pub(super) struct Commits {
    read: Option<ReadCommit>,
    heard: usize,
    commands: Vec<GitCommand>,
    made: Vec<(String, SessionId)>,
}

fn remember<T>(list: &mut Vec<T>, new: T) {
    if list.len() >= REMEMBERED {
        list.remove(0);
    }
    list.push(new);
}

impl Cockpit {
    pub fn commit_read(&self) -> Option<ReadCommit> {
        self.commits.read
    }

    pub fn read_commit(&mut self, project: ProjectId, id: CommitId, cx: &mut Context<Self>) {
        let read = Some(ReadCommit { project, id });
        if self.commits.read != read {
            self.commits.read = read;
            cx.notify();
        }
    }

    pub fn leave_commit(&mut self, cx: &mut Context<Self>) -> bool {
        let was_open = self.commits.read.take().is_some();
        if was_open {
            cx.notify();
        }
        was_open
    }

    pub(super) fn turn_from_commit(&mut self) {
        self.commits.read = None;
    }

    pub(crate) fn kept_history(&self) -> Option<Arc<Store>> {
        self.store.clone()
    }

    pub(crate) fn commits_heard(&self) -> usize {
        self.commits.heard
    }

    pub(crate) fn commits_told(&self) -> (Vec<GitCommand>, Vec<(String, SessionId)>) {
        (self.commits.commands.clone(), self.commits.made.clone())
    }

    pub(super) fn hear_commits(&mut self, batch: &[BusRecv]) {
        for message in batch {
            let BusRecv::Event(event) = message else {
                continue;
            };
            let BusEvent::Trace(event) = event else {
                continue;
            };
            if let Some(command) = GitCommand::of(event) {
                remember(&mut self.commits.commands, command);
                self.commits.heard += 1;
            }
        }
    }

    pub(super) fn commit_was_made(
        &mut self,
        session: SessionId,
        id: CommitId,
        cx: &mut Context<Self>,
    ) {
        let hash = id.to_string();
        remember(&mut self.commits.made, (hash.clone(), session));
        self.commits.heard += 1;
        let Some(pen) = self.pen.clone() else {
            return;
        };
        cx.background_spawn(async move {
            if let Err(error) = pen.writes(StoreAsk::Commit { session, hash }).await {
                tracing::warn!(%error, "who made the commit is not kept");
            }
        })
        .detach();
    }
}
