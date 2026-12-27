use std::path::Path;

use ade_core::SessionId;
use ade_git::Watch;
use gpui_kit::{AppContext as _, Context};

use crate::cockpit::Cockpit;

#[derive(Default)]
pub(in crate::cockpit) enum Watching {
    #[default]
    Opening,
    Live {
        _kept: Watch,
    },
    Blind,
}

impl Watching {
    pub(in crate::cockpit) fn of(started: Option<Watch>) -> Self {
        started.map_or(Self::Blind, |watch| Self::Live { _kept: watch })
    }

    pub(in crate::cockpit) fn is_opening(&self) -> bool {
        matches!(self, Self::Opening)
    }

    fn is_blind(&self) -> bool {
        matches!(self, Self::Blind)
    }
}

impl Cockpit {
    pub fn does_not_follow_git(&self, session: SessionId) -> bool {
        let root = self
            .state
            .session(session)
            .map(|session| &session.project_root);
        root.and_then(|root| self.gits.roots.get(root))
            .is_some_and(|tracked| tracked.watch.is_blind())
    }

    pub fn reads_git_anew(&mut self, session: SessionId, cx: &mut Context<Self>) {
        let root = self
            .state
            .session(session)
            .map(|session| session.project_root.clone());
        if let Some(root) = root {
            self.refresh_git(&root, cx);
        }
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_watch_that_did_not_start_is_blind_and_not_still_opening() {
        let blind = Watching::of(None);
        assert!(blind.is_blind() && !blind.is_opening());
        assert!(Watching::default().is_opening());
    }
}
