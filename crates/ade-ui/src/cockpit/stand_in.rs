use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use ade_core::SessionId;
use ade_git::CommitId;
use ade_words as say;
use gpui_kit::{App, AppContext as _, Context, Task};
use tokio::sync::mpsc::UnboundedSender;

use super::git::{GitView, Tracked, Watching};
use super::review::{GitAction, GitNote};
use super::{Availability, Change, Cockpit, DemoGround};

const PRETENDED: u32 = 64;

pub(crate) fn pretended() -> CommitId {
    CommitId::numbered(PRETENDED)
}

pub(crate) fn pretended_merge() -> CommitId {
    CommitId::numbered(PRETENDED + 1)
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ForTheStage {
    Prompt(SessionId, String),
    Commit(SessionId, String),
    Push(SessionId),
}

#[derive(Default)]
pub(super) struct StandIns {
    sessions: HashSet<SessionId>,
    not_yet: HashSet<SessionId>,
    commits: Vec<(SessionId, String)>,
    walks: HashSet<SessionId>,
    has_merged: bool,
    ear: Option<UnboundedSender<ForTheStage>>,
}

impl Cockpit {
    pub fn use_demo_ground(&mut self, ground: Option<DemoGround>) {
        self.demo_ground = ground;
    }

    pub fn stand_in(
        &mut self,
        sessions: impl IntoIterator<Item = SessionId>,
        ear: UnboundedSender<ForTheStage>,
        cx: &mut Context<Self>,
    ) {
        self.stand_ins = StandIns {
            sessions: sessions.into_iter().collect(),
            not_yet: HashSet::new(),
            commits: Vec::new(),
            walks: HashSet::new(),
            has_merged: false,
            ear: Some(ear),
        };
        self.watch = std::mem::take(&mut self.watch).stand_in();
        self.codex = Availability::Found;
        cx.notify();
    }

    pub fn stand_in_too(&mut self, session: SessionId, cx: &mut Context<Self>) {
        self.stand_ins.sessions.insert(session);
        cx.notify();
    }

    pub(crate) fn pretended_commits(&self) -> impl Iterator<Item = (&str, &str)> {
        let made = self.stand_ins.commits.iter();
        made.filter_map(|(session, message)| {
            let session = self.state.session(*session)?;
            Some((session.branch.as_deref()?, message.as_str()))
        })
    }

    pub(super) fn commits_pretended_by(&self, session: SessionId) -> u32 {
        let made = self.stand_ins.commits.iter();
        let made = made.filter(|(known, _)| *known == session).count();
        u32::try_from(made).unwrap_or(u32::MAX)
    }

    pub(crate) fn has_pretended_a_merge(&self) -> bool {
        self.stand_ins.has_merged
    }

    pub(crate) fn pretends_a_merge(&mut self, cx: &mut Context<Self>) {
        self.stand_ins.has_merged = true;
        cx.notify();
    }

    pub(crate) fn is_walked(&self) -> bool {
        !self.stand_ins.walks.is_empty()
    }

    pub(crate) fn may_walk(&mut self, session: SessionId) {
        self.stand_ins.walks.insert(session);
    }

    pub(crate) fn stand_in_starts(&mut self, session: SessionId, cx: &mut Context<Self>) {
        self.agent_started(session, cx);
        cx.notify();
    }

    pub(crate) fn holds_commits_of(&mut self, session: SessionId, holds: bool) {
        match holds {
            true => self.stand_ins.not_yet.insert(session),
            false => self.stand_ins.not_yet.remove(&session),
        };
    }

    pub(super) fn stands_in(&self, session: SessionId) -> bool {
        self.stand_ins.sessions.contains(&session)
    }

    pub fn has_agent(&self, session: SessionId, cx: &App) -> bool {
        self.stand_ins.sessions.contains(&session)
            || self.has_a_guest(session)
            || self.terminals.read(cx).running_agent(session, cx).is_some()
    }

    fn tells_the_stage(&self, heard: ForTheStage) -> bool {
        let ear = self.stand_ins.ear.as_ref();
        ear.is_some_and(|ear| ear.send(heard).is_ok())
    }

    pub(super) fn stand_in_hears(&self, session: SessionId, text: &str) -> bool {
        self.stand_ins.sessions.contains(&session)
            && self.tells_the_stage(ForTheStage::Prompt(session, text.to_owned()))
    }

    pub(super) fn pretends(
        &mut self,
        session: SessionId,
        action: &GitAction,
        cx: &mut Context<Self>,
    ) -> bool {
        if !self.stand_ins.sessions.contains(&session) {
            return false;
        }
        let Some(root) = self.git_root_of(session) else {
            return true;
        };
        let note = match action {
            GitAction::Commit(_) if self.stand_ins.not_yet.contains(&session) => {
                GitNote::said(say::demo::not_done_yet())
            }
            GitAction::Commit(message) => {
                let subject = message.lines().next().unwrap_or_default().to_owned();
                self.tells_the_stage(ForTheStage::Commit(session, subject.clone()));
                self.stand_ins.commits.push((session, subject));
                cx.emit(Change::Committed(session));
                GitNote::done(say::cockpit::committed_as(pretended().short()))
            }
            GitAction::Push if self.stand_ins.walks.contains(&session) => {
                self.tells_the_stage(ForTheStage::Push(session));
                GitNote::done(say::cockpit::pushed())
            }
            _ => GitNote::said(say::window::this_is_demo_close()),
        };
        self.finish_review(&root, Some(note), cx);
        cx.notify();
        true
    }

    pub fn show_git(&mut self, root: PathBuf, view: GitView, cx: &mut Context<Self>) {
        let known = self.gits.roots.get(&root);
        let first_head = known.and_then(|known| known.first_head.clone());
        let first_head = first_head.unwrap_or_else(|| view.snapshot.head.clone());
        let work = known.map(|known| known.work.clone()).unwrap_or_default();
        let work = work.sees(&view);
        self.gits.roots.insert(
            root,
            Tracked {
                view: Some(Arc::new(view)),
                first_head: Some(first_head),
                work,
                ..Tracked::listening(Task::ready(()))
            },
        );
        cx.notify();
    }

    pub fn git_is_not_watched(&mut self, root: &Path, cx: &mut Context<Self>) {
        let Some(tracked) = self.gits.roots.get_mut(root) else {
            return;
        };
        let was = std::mem::replace(&mut tracked.watch, Watching::Blind);
        cx.background_spawn(async move { drop(was) }).detach();
        cx.notify();
    }
}
