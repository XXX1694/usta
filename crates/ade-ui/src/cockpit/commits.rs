use std::collections::HashSet;
use std::path::Path;
use std::sync::Arc;

use ade_core::{
    BusEvent, BusRecv, Claim, GitCommand, ProjectId, Proof, SessionId, Store, StoreAsk, StoreError,
    TaskSession,
};
use ade_git::{CommitId, Made};
use gpui_kit::{AppContext as _, Context};

use super::{Cockpit, GitView};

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

fn is_the_file(known: &str, committed: &str) -> bool {
    let path = Path::new(known);
    known == committed || (path.is_absolute() && path.ends_with(committed))
}

fn newest_of_the_work(
    proof: &Proof,
    newest_first: &[&Made],
    is_its_own: impl Fn(&Made) -> bool,
) -> Option<usize> {
    let (began, ended) = (proof.began_at.timestamp(), proof.ended_at.timestamp());
    let mut loose: Vec<&str> = proof.changes.iter().map(|it| it.path.as_str()).collect();
    let mut takes_some = |commit: &Made| {
        let before = loose.len();
        loose.retain(|known| !commit.paths.iter().any(|path| is_the_file(known, path)));
        loose.len() < before
    };
    let mut newest = None;
    for (place, commit) in newest_first.iter().enumerate().rev() {
        let takes_the_work = commit.at >= began && takes_some(commit);
        if takes_the_work || commit.at < ended || is_its_own(commit) {
            newest = Some(place);
        }
    }
    newest
}

impl Cockpit {
    pub(crate) fn proven_from(&self, session: &TaskSession, view: &GitView) -> Option<usize> {
        let proof = self.proof_of(session)?;
        let all: Vec<&Made> = view.made.iter().chain(&view.earlier).collect();
        let is_its_own = |commit: &Made| self.commits.maker_of(commit) == Some(session.id);
        let newest = newest_of_the_work(proof, &all, is_its_own);
        newest.filter(|place| *place < view.made.len())
    }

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

#[cfg(test)]
mod tests {
    use ade_core::{ProvenChange, time};

    use super::*;

    const MENU: &str = "src/menu.js";
    const CART: &str = "src/cart.js";

    fn proof(paths: &[&str]) -> (Proof, i64) {
        let at = time::now();
        let mut proof = Proof::begins(SessionId::new(), "Add raf", at);
        proof.changes.extend(paths.iter().map(|path| ProvenChange {
            path: (*path).to_owned(),
            added: 1,
            removed: 0,
        }));
        (proof, at.timestamp())
    }

    fn commit(at: i64, paths: &[&str]) -> Made {
        Made {
            id: CommitId::numbered(1),
            at,
            subject: "Add raf".to_owned(),
            paths: paths.iter().map(|path| (*path).to_owned()).collect(),
            files: 1,
            added: 1,
            removed: 0,
        }
    }

    fn found(proof: &Proof, newest_first: &[Made]) -> Option<usize> {
        let all: Vec<&Made> = newest_first.iter().collect();
        newest_of_the_work(proof, &all, |_| false)
    }

    #[test]
    fn the_word_belongs_to_the_commit_that_took_the_work() {
        let (one, at) = proof(&[MENU]);
        let own = commit(at + 5, &[MENU]);
        let later = commit(at + 9, &[MENU]);
        assert_eq!(found(&one, std::slice::from_ref(&own)), Some(0));
        assert_eq!(found(&one, &[later.clone(), own.clone()]), Some(1));
        let other = commit(at + 9, &["src/old/menu.js"]);
        assert_eq!(found(&one, &[other.clone(), own.clone()]), Some(1));
        assert_eq!(found(&one, &[other]), None, "none of these is its own");
        let (far, at) = proof(&["/work/harbor/src/menu.js"]);
        assert_eq!(found(&far, &[commit(at, &[MENU])]), Some(0));
    }

    #[test]
    fn work_that_went_in_two_commits_reaches_to_the_second() {
        let (two, at) = proof(&[MENU, CART]);
        let (menu, cart) = (commit(at + 3, &[MENU]), commit(at + 6, &[CART]));
        let by_hand = commit(at + 9, &[MENU, CART]);
        assert_eq!(found(&two, &[by_hand, cart, menu]), Some(1));
    }

    #[test]
    fn a_commit_that_was_there_when_it_was_checked_is_under_the_word() {
        let (nothing_new, at) = proof(&[]);
        let (before, after) = (commit(at - 60, &[CART]), commit(at + 60, &[CART]));
        assert_eq!(found(&nothing_new, &[after.clone(), before]), Some(1));
        let own = newest_of_the_work(&nothing_new, &[&after], |_| true);
        assert_eq!(own, Some(0), "it is known to be made by the session");
    }
}
