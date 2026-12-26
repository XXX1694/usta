use std::path::{Path, PathBuf};

use ade_core::forge::{Kind, Repo};
use ade_forge::is_signed_in;
use ade_git::{FolderCommand, GitError, Snag};
use ade_words as say;

use super::Doing;
use crate::fault::{Errand, Mend};
use crate::forge::WayIn;

const WITH_A_PASSWORD: &str = "https://";

pub(super) fn github_that_asks_for_a_password(address: &str) -> Option<Repo> {
    let place = address.strip_prefix(WITH_A_PASSWORD)?;
    let repo = Repo::at(address).filter(|repo| repo.kind == Kind::GitHub)?;
    (!place.contains('@')).then_some(repo)
}

pub(super) fn way_to_be_known(repo: &Repo, is_signed_in: bool, asks_gh: bool) -> Option<Mend> {
    match (is_signed_in, asks_gh) {
        (false, _) => Some(WayIn::on_this_mac(repo.kind).mend(repo)),
        (true, false) => Some(Mend::Run(Errand::LetGitAsk(repo.clone()))),
        (true, true) => None,
    }
}

#[derive(Clone, Debug, Default)]
pub(super) struct Around {
    pub(super) page: Option<String>,
    pub(super) address: Option<String>,
    pub(super) signs_in: Option<Mend>,
    pub(super) has_answered: bool,
    pub(super) is_for_one_project: bool,
    pub(super) untrusted: Option<PathBuf>,
    pub(super) private: Option<PathBuf>,
    pub(super) brings: Vec<FolderCommand>,
}

impl Around {
    pub(super) fn of(snag: Snag, error: &GitError, root: &Path) -> Self {
        let is_about_the_server = matches!(
            snag,
            Snag::NoAccess
                | Snag::NoSuchRepository
                | Snag::Unrelated
                | Snag::FirstCommit
                | Snag::SignIn
                | Snag::StrangeServer
                | Snag::Offline
        );
        let asks = (snag == Snag::SignIn).then(|| ade_git::origin_address(root));
        let github = asks.flatten();
        let github = github.and_then(|address| github_that_asks_for_a_password(&address));
        Self {
            signs_in: github.and_then(|repo| {
                let asks_gh = ade_git::asks_gh_who_you_are(root, &repo.domain);
                way_to_be_known(&repo, is_signed_in(&repo), asks_gh)
            }),
            page: is_about_the_server
                .then(|| ade_git::home_page(root))
                .flatten(),
            address: is_about_the_server
                .then(|| ade_git::origin_address(root))
                .flatten(),
            has_answered: is_about_the_server && ade_git::has_met_origin(root),
            is_for_one_project: snag == Snag::NoIdentity && !ade_git::introduces_everywhere(root),
            untrusted: ade_git::untrusted_folder(error),
            private: match error {
                GitError::InTheWay(files) => files.first().map(|file| root.join(file)),
                _ => None,
            },
            brings: match error {
                GitError::Untrusted(commands) => commands.clone(),
                _ => Vec::new(),
            },
        }
    }

    pub(super) fn how_to_sign_in(&self) -> fn() -> &'static str {
        match &self.signs_in {
            Some(Mend::Run(Errand::LetGitAsk(_))) => say::fault::git_does_not_ask_gh,
            Some(_) => say::fault::github_takes_no_password,
            None => say::fault::push_once_in_terminal,
        }
    }

    pub(super) fn corrects(&self, doing: &Doing) -> Option<Mend> {
        doing
            .session
            .map(|session| Mend::AddServer(session, self.address.clone()))
    }

    pub(super) fn corrects_if_new(&self, doing: &Doing) -> Option<Mend> {
        self.corrects(doing).filter(|_| !self.has_answered)
    }
}
