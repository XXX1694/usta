use std::fmt;
use std::path::Path;
use std::sync::Arc;

use ade_core::ProjectId;
use ade_project::Approvals;
use ade_services::{Bases, Docker, Given};

pub type FindsDocker = Arc<dyn Fn() -> Option<Docker> + Send + Sync>;

#[derive(Clone)]
pub struct OwnBases {
    approvals: Approvals,
    project: ProjectId,
    finds: FindsDocker,
}

impl fmt::Debug for OwnBases {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("OwnBases")
            .field("project", &self.project)
            .finish_non_exhaustive()
    }
}

impl OwnBases {
    pub fn of(approvals: Approvals, project: ProjectId, finds: FindsDocker) -> Self {
        Self {
            approvals,
            project,
            finds,
        }
    }

    fn at(&self, root: &Path) -> Bases {
        let approved = self.approvals.load_bases(self.project);
        let approved = approved.unwrap_or_else(|error| {
            tracing::warn!(%error, "which bases a worktree gets is not known");
            Vec::new()
        });
        Bases::of(root, (self.finds)(), approved)
    }

    pub(crate) fn gives(&self, root: &Path, copy: &Path, branch: Option<&str>) -> Given {
        let given = self.at(root).gives(copy, branch);
        if let Err(error) = ade_git::bases_are_given(copy, &given.files) {
            tracing::warn!(kind = %error.in_short(), "the base of a worktree would keep it");
        }
        given
    }

    pub fn known_to(&self, root: &Path, copy: &Path) -> Given {
        self.at(root).known_to(copy)
    }

    pub(crate) fn takes_back_from_the_gone(&self, root: &Path, folder: &Path) {
        self.at(root).takes_back_from_the_gone(folder);
    }
}
