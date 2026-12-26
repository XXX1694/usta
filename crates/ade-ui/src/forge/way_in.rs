use ade_core::Lack;
use ade_core::forge::{Kind, Repo};
use ade_forge::{Doors, can_install_here, is_here, program_of};
use ade_words as say;

use crate::fault::{Errand, Mend};

const PAGE_OF_GH: &str = "https://cli.github.com";
const PAGE_OF_GLAB: &str = "https://gitlab.com/gitlab-org/cli#installation";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WayIn {
    SignIn,
    SignInAgain,
    Install,
    Download,
}

pub(crate) fn page_of_the_program(kind: Kind) -> &'static str {
    match kind {
        Kind::GitHub => PAGE_OF_GH,
        Kind::GitLab => PAGE_OF_GLAB,
    }
}

impl WayIn {
    pub(crate) fn out_of(lack: &Lack, doors: &dyn Doors) -> Option<Self> {
        match lack {
            Lack::NoSignIn => Some(WayIn::SignIn),
            Lack::SignInExpired => Some(WayIn::SignInAgain),
            Lack::NoProgram if doors.can_install() => Some(WayIn::Install),
            Lack::NoProgram => Some(WayIn::Download),
            _ => None,
        }
    }

    pub(crate) fn on_this_mac(kind: Kind) -> Self {
        match (is_here(kind), can_install_here()) {
            (true, _) => WayIn::SignIn,
            (false, true) => WayIn::Install,
            (false, false) => WayIn::Download,
        }
    }

    pub(crate) fn label(self, kind: Kind) -> &'static str {
        match (self, kind) {
            (WayIn::SignIn | WayIn::SignInAgain, Kind::GitHub) => say::pr::sign_in_to_github(),
            (WayIn::SignIn | WayIn::SignInAgain, Kind::GitLab) => say::pr::sign_in_to_gitlab(),
            (WayIn::Install, Kind::GitHub) => say::pr::install_gh(),
            (WayIn::Install, Kind::GitLab) => say::pr::install_glab(),
            (WayIn::Download, Kind::GitHub) => say::pr::download_gh(),
            (WayIn::Download, Kind::GitLab) => say::pr::download_glab(),
        }
    }

    pub(crate) fn told(self, kind: Kind) -> String {
        match self {
            WayIn::SignIn | WayIn::SignInAgain => say::pr::sign_in_to_open(kind.name()),
            WayIn::Install | WayIn::Download => say::pr::program_to_open(program_of(kind)),
        }
    }

    pub(crate) fn mend(self, repo: &Repo) -> Mend {
        match self {
            WayIn::SignIn | WayIn::SignInAgain => Mend::Run(Errand::SignIn(repo.clone())),
            WayIn::Install => Mend::Run(Errand::InstallForge(repo.kind)),
            WayIn::Download => Mend::OpenPage(page_of_the_program(repo.kind).to_owned()),
        }
    }
}

#[cfg(test)]
mod tests {
    use std::path::Path;
    use std::sync::Arc;

    use ade_forge::Door;
    use ade_words::{Tongue, said_in};

    use super::*;

    struct Shut {
        has_brew: bool,
    }

    impl Doors for Shut {
        fn door(&self, _: Kind) -> Result<Arc<dyn Door>, Lack> {
            Err(Lack::NoProgram)
        }

        fn is_in_the_history(&self, _: &Path, _: &str) -> bool {
            false
        }

        fn can_install(&self) -> bool {
            self.has_brew
        }
    }

    #[test]
    fn whoever_is_not_in_gets_one_way_in_and_its_command() {
        let repo = Repo::at("git@github.com:harbor/app.git").unwrap();
        let out = |lack: Lack, has_brew: bool| WayIn::out_of(&lack, &Shut { has_brew });
        for (way, label, told, line) in [
            (
                out(Lack::NoSignIn, false),
                "Войти в GitHub",
                "Чтобы открыть PR, войдите в GitHub",
                Some("gh auth login --hostname github.com"),
            ),
            (
                out(Lack::NoProgram, true),
                "Установить gh",
                "Чтобы открыть PR, нужна программа gh",
                Some("brew install gh"),
            ),
            (
                out(Lack::NoProgram, false),
                "Скачать gh",
                "Чтобы открыть PR, нужна программа gh",
                None,
            ),
        ] {
            let way = way.unwrap();
            let said = said_in(Tongue::Russian, || {
                (way.label(repo.kind), way.told(repo.kind))
            });
            assert_eq!(said, (label, told.to_owned()));
            assert_eq!(way.mend(&repo).line().as_deref(), line);
        }
        assert_eq!(out(Lack::Offline, true), None, "it passes by itself");
    }
}
