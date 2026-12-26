use std::path::PathBuf;

use ade_bridge::Installer;
use ade_core::AgentKind;

use super::Launch;
use super::agents::Origin;

pub(super) struct Lent {
    installer: Installer,
    whole: String,
    beside_their_own_line: String,
}

#[derive(Clone)]
pub(super) struct Errand {
    installer: Installer,
    folder: PathBuf,
}

impl Lent {
    pub(super) fn of(installer: Installer) -> Self {
        Self {
            whole: installer.for_one_session(),
            beside_their_own_line: installer.beside_their_own_line(),
            installer,
        }
    }

    pub(super) fn settings(&self, has_its_own_line: bool) -> &str {
        match has_its_own_line {
            true => &self.beside_their_own_line,
            false => &self.whole,
        }
    }

    pub(super) fn before(&self, launch: &Launch) -> Option<Errand> {
        let is_claude = matches!(
            launch.origin,
            Origin::Agent {
                kind: AgentKind::Claude,
                ..
            }
        );
        is_claude.then(|| Errand {
            installer: self.installer.clone(),
            folder: launch.directory.clone(),
        })
    }
}

impl Errand {
    pub(super) fn is_run(&self) {
        if let Err(error) = self.installer.mends(&self.folder) {
            let folder = self.folder.display();
            tracing::warn!(%error, %folder, "the hook file was not put right before the start");
        }
    }
}
