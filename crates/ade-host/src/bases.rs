use std::fmt;
use std::path::Path;
use std::sync::Arc;

use ade_core::{Base, ProjectId};
use ade_project::Approvals;
use ade_services::{Bases, Docker, Given, Work, given_in};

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

    fn approved(&self) -> Option<Vec<Base>> {
        let approved = self.approvals.load_bases(self.project);
        let told = approved.inspect_err(|error| {
            tracing::warn!(%error, "which bases a worktree gets is not known");
        });
        told.ok()
    }

    pub(crate) fn gives(&self, root: &Path, copy: &Path, work: Work<'_>) -> Given {
        let given = match self.approved() {
            Some(approved) => Bases::of(root, (self.finds)(), approved).gives(copy, work),
            None => Bases::of(root, None, Vec::new()).leaves_as_it_is(copy),
        };
        if let Err(error) = ade_git::bases_are_given(copy, &given.files) {
            tracing::warn!(kind = %error.in_short(), "the base of a worktree would keep it");
        }
        given
    }

    pub fn known_to(&self, root: &Path, copy: &Path) -> Given {
        let bases = Bases::of(root, None, Vec::new());
        match self.approved() {
            Some(_) => bases.known_to(copy),
            None => bases.leaves_as_it_is(copy),
        }
    }

    pub(crate) fn takes_back_from_the_gone(&self, root: &Path, folder: &Path) {
        if let Some(approved) = self.approved() {
            Bases::of(root, (self.finds)(), approved).takes_back_from_the_gone(folder);
        }
    }

    pub(crate) fn given_in(root: &Path, folder: &Path) -> Vec<String> {
        given_in(root, folder)
    }
}
