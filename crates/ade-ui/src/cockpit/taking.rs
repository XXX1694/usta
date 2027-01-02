use std::collections::HashMap;
use std::path::PathBuf;

use ade_core::SessionId;
use ade_core::forge::PrState;
use ade_git::{GitError, InTheWay, TakenIn};
use ade_words as say;
use gpui_kit::{AppContext as _, Context};

use super::{Cockpit, PanelTab};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Offer {
    Take,
    Join,
}

impl Offer {
    pub(crate) fn label(self) -> &'static str {
        match self {
            Offer::Take => say::taking::take(),
            Offer::Join => say::taking::join(),
        }
    }

    fn after(self, why: &InTheWay) -> Offer {
        match (self, why) {
            (Offer::Join, _) => Offer::Join,
            (_, InTheWay::OwnCommits(_) | InTheWay::BothChange(_)) => Offer::Join,
            _ => Offer::Take,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Taking {
    Looks,
    Level,
    Lags,
    Takes,
    Came(u32),
    Stays(String, Offer),
}

impl Taking {
    pub(crate) fn told(&self, lags: impl FnOnce() -> String) -> Option<(String, Option<Offer>)> {
        Some(match self {
            Taking::Lags => (lags(), Some(Offer::Take)),
            Taking::Takes => (say::taking::is_taking().to_owned(), None),
            Taking::Came(commits) => (say::taking::came(*commits as usize), None),
            Taking::Stays(why, offer) => (why.clone(), Some(*offer)),
            Taking::Looks | Taking::Level => return None,
        })
    }
}

#[derive(Default)]
pub(super) struct Takings(HashMap<SessionId, (u64, Taking)>);

struct Merged {
    number: u64,
    base: String,
    root: PathBuf,
}

fn told_of(files: &[String], told: impl Fn(&str) -> String) -> String {
    let first = files.first().map(|file| told(file)).unwrap_or_default();
    match files.len() {
        0 | 1 => first,
        many => format!("{first} · {}", say::project::and_more_files(many - 1)),
    }
}

fn told(why: InTheWay) -> String {
    match why {
        InTheWay::AnotherBranch(branch) => say::taking::another_branch(branch),
        InTheWay::Unfinished => say::taking::unfinished().to_owned(),
        InTheWay::Loose(files) => say::taking::loose(files as usize),
        InTheWay::OwnCommits(commits) => say::taking::own_commits(commits as usize),
        InTheWay::OwnFiles(files) => told_of(&files, |file| say::taking::own_file(file)),
        InTheWay::OwnEdits(files) => told_of(&files, |file| say::taking::own_edit(file)),
        InTheWay::BothChange(files) => told_of(&files, |file| say::taking::both_change(file)),
    }
}

fn after(taken: Result<TakenIn, GitError>, tried: Offer) -> Taking {
    match taken {
        Ok(TakenIn::Nothing) => Taking::Level,
        Ok(TakenIn::Commits(commits)) => Taking::Came(commits),
        Ok(TakenIn::Not(why)) => {
            let offer = tried.after(&why);
            Taking::Stays(told(why), offer)
        }
        Err(error) => {
            tracing::warn!(kind = %error.in_short(), "what was merged did not come");
            Taking::Stays(say::taking::did_not().to_owned(), tried)
        }
    }
}

impl Cockpit {
    fn merged_by(&self, session: SessionId) -> Option<Merged> {
        let seen = self.pr_of(session)?.seen.as_ref()?;
        let project = self.state.session(session)?.project_id?;
        (seen.state == PrState::Merged).then_some(Merged {
            number: seen.id.number,
            base: seen.base.clone(),
            root: self.state.project(project)?.root.clone(),
        })
    }

    pub(super) fn looks_at_the_project_after_a_merge(&mut self, cx: &mut Context<Self>) {
        let Some(session) = self.selected.filter(|_| self.demo_ground.is_none()) else {
            return;
        };
        let Some(Merged { number, base, root }) = self.merged_by(session) else {
            return;
        };
        let known = self.takings.0.get(&session);
        if known.is_some_and(|(known, _)| *known == number) {
            return;
        }
        self.takings.0.insert(session, (number, Taking::Looks));
        let looked = cx.background_spawn(async move { ade_git::lags_behind(&root, &base) });
        cx.spawn(async move |this, cx| {
            let stands = match looked.await {
                Ok(0) => Taking::Level,
                Ok(_) => Taking::Lags,
                Err(error) => {
                    tracing::debug!(kind = %error.in_short(), "the project was not compared");
                    Taking::Level
                }
            };
            this.update(cx, |this, cx| {
                this.takings.0.insert(session, (number, stands));
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    pub fn taking_of(&self, session: SessionId) -> Option<(&Taking, &str)> {
        let (number, taking) = self.takings.0.get(&session)?;
        let seen = self.pr_of(session)?.seen.as_ref()?;
        if seen.state != PrState::Merged || seen.id.number != *number {
            return None;
        }
        let base = &seen.base;
        let is_told = !matches!(taking, Taking::Looks | Taking::Level);
        is_told.then_some((taking, base.as_str()))
    }

    pub(crate) fn lags_behind(&mut self, (session, number): (SessionId, u64)) {
        self.takings.0.insert(session, (number, Taking::Lags));
    }

    pub(crate) fn is_told_at_the_foot(&self, session: SessionId) -> bool {
        let known = self.state.session(session);
        let has_a_foot = known.is_some_and(|known| self.git_of(known).is_some());
        has_a_foot
            && self.panel_in_view()
            && self.panel_tab() == PanelTab::Changes
            && self.panel_session_in_sight() == Some(session)
    }

    pub fn takes_into_the_project(
        &mut self,
        session: SessionId,
        offer: Offer,
        cx: &mut Context<Self>,
    ) {
        let Some(Merged { number, base, root }) = self.merged_by(session) else {
            return;
        };
        if self.stands_in(session) {
            self.takings.0.insert(session, (number, Taking::Came(3)));
            return cx.notify();
        }
        self.takings.0.insert(session, (number, Taking::Takes));
        cx.notify();
        let folder = root.clone();
        let taken = cx.background_spawn(async move {
            match offer {
                Offer::Take => ade_git::take_in(&folder, &base),
                Offer::Join => ade_git::join_in(&folder, &base),
            }
        });
        cx.spawn(async move |this, cx| {
            let stands = after(taken.await, offer);
            this.update(cx, |this, cx| {
                this.takings.0.insert(session, (number, stands));
                this.refresh_git(&root, cx);
                cx.notify();
            })
            .ok();
        })
        .detach();
    }
}

#[cfg(test)]
mod tests {
    use ade_words::{Tongue, here};

    use super::*;

    #[test]
    fn once_the_button_merges_it_does_not_go_back_to_bringing() {
        let offered = |taken, tried| match after(taken, tried) {
            Taking::Stays(_, offer) => offer,
            other => panic!("{other:?}"),
        };
        let own = Ok(TakenIn::Not(InTheWay::OwnCommits(1)));
        assert_eq!(offered(own, Offer::Take), Offer::Join);
        let file = || Ok(TakenIn::Not(InTheWay::OwnEdits(vec!["new.txt".to_owned()])));
        assert_eq!(offered(file(), Offer::Take), Offer::Take);
        assert_eq!(offered(file(), Offer::Join), Offer::Join, "no circle");
        assert_eq!(offered(Err(GitError::Detached), Offer::Join), Offer::Join);
    }

    #[test]
    fn a_file_in_the_way_is_named() {
        let _english = here(Tongue::English);
        let files = |names: &[&str]| names.iter().map(|&name| name.to_owned()).collect();
        let stays = |why| match after(Ok(TakenIn::Not(why)), Offer::Take) {
            Taking::Stays(told, Offer::Take) => told,
            other => panic!("{other:?}"),
        };
        assert_eq!(
            stays(InTheWay::OwnFiles(files(&[".env"]))),
            "The new commits bring .env, and the project folder already has yours"
        );
        assert_eq!(
            stays(InTheWay::OwnEdits(files(&["menu.txt", "prices.txt"]))),
            "The new commits bring menu.txt, and your version is not committed · and 1 more file"
        );
    }
}
