use std::collections::HashMap;

use ade_core::SessionId;
use ade_core::forge::{Kind, Repo};
use gpui_kit::Context;

use crate::cockpit::Cockpit;
use crate::forge::WayIn;

#[derive(Default)]
pub(super) struct WaysIn(HashMap<(Kind, String), WayIn>);

fn server_of(repo: &Repo) -> (Kind, String) {
    (repo.kind, repo.domain.clone())
}

impl WaysIn {
    pub(super) fn learns(&mut self, repo: &Repo, way: Option<WayIn>) {
        match way {
            Some(way) => self.0.insert(server_of(repo), way),
            None => self.0.remove(&server_of(repo)),
        };
    }
}

impl Cockpit {
    pub fn way_in_to(&self, repo: &Repo) -> Option<WayIn> {
        self.forge.ways_in.0.get(&server_of(repo)).copied()
    }

    pub(crate) fn way_in_to_a(&self, kind: Kind) -> Option<WayIn> {
        let mut known = self.forge.ways_in.0.iter();
        let found = known.find(|((server, _), _)| *server == kind);
        found.map(|(_, way)| *way)
    }

    fn repo_with_something_to_open(&self, session: SessionId) -> Option<Repo> {
        let session = self.state.session(session)?;
        let git = self.git_of(session)?;
        let has_work = git.unmerged > 0 && !git.on_base() && git.snapshot.branch.is_some();
        git.repo.clone().filter(|_| has_work)
    }

    pub(super) fn looks_for_a_way_in(&mut self, shown: Option<SessionId>, cx: &mut Context<Self>) {
        let repo = shown.and_then(|session| self.repo_with_something_to_open(session));
        if let Some(repo) = repo {
            self.read_the_rules(&repo, false, cx);
        }
    }

    pub(in crate::cockpit) fn looks_for_a_way_in_again(&mut self, cx: &mut Context<Self>) {
        if self.forge.ways_in.0.is_empty() {
            return;
        }
        for repo in self.forge.deeds.repos_without_rules() {
            self.read_the_rules(&repo, true, cx);
        }
    }
}
