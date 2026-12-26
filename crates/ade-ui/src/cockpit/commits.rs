use std::collections::HashSet;
use std::sync::Arc;

use ade_core::{
    BusEvent, BusRecv, Claim, GitCommand, ProjectId, SessionId, Store, StoreAsk, StoreError,
    TaskSession,
};
use ade_git::{CommitId, Made};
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
    before: Before,
}

#[derive(Default)]
struct Before {
    asked: HashSet<ProjectId>,
    commands: Vec<GitCommand>,
    made: Vec<(String, SessionId)>,
}

impl Commits {
    fn maker_of(&self, commit: &Made) -> Option<SessionId> {
        let hash = commit.id.to_string();
        let mut made = self.made.iter().chain(&self.before.made);
        if let Some((_, session)) = made.find(|(known, _)| *known == hash) {
            return Some(*session);
        }
        let claims = |wanted: Claim| {
            let all = self.commands.iter().chain(&self.before.commands);
            let own = all.filter(|it| it.made(&hash, &commit.subject, it.to) == Some(wanted));
            let sessions: HashSet<SessionId> = own.map(|it| it.session).collect();
            sessions
        };
        [Claim::Told, Claim::Named]
            .into_iter()
            .map(claims)
            .find(|sessions| !sessions.is_empty())
            .filter(|sessions| sessions.len() == 1)
            .and_then(|sessions| sessions.into_iter().next())
    }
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

    pub(crate) fn were_made_by_another(&self, session: &TaskSession, commits: &[Made]) -> bool {
        let is_anothers = |commit: &Made| {
            let maker = self.commits.maker_of(commit);
            maker.is_some_and(|maker| maker != session.id)
        };
        !commits.is_empty() && commits.iter().all(is_anothers)
    }

    pub(super) fn learns_who_committed(&mut self, id: SessionId, cx: &mut Context<Self>) {
        let project = self
            .state
            .session(id)
            .and_then(|session| session.project_id);
        let Some((project, store)) = project.zip(self.store.clone()) else {
            return;
        };
        if !self.commits.before.asked.insert(project) {
            return;
        }
        let read = cx.background_spawn(async move {
            Ok::<_, StoreError>((store.git_commands(project)?, store.commits_made(project)?))
        });
        cx.spawn(async move |this, cx| {
            let read = read.await;
            this.update(cx, |this, cx| match read {
                Ok((commands, made)) => {
                    this.commits.before.commands.extend(commands);
                    this.commits.before.made.extend(made);
                    cx.notify();
                }
                Err(error) => {
                    this.commits.before.asked.remove(&project);
                    tracing::warn!(%error, "who made the commits is not known");
                }
            })
            .ok();
        })
        .detach();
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
