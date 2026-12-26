use std::path::Path;

use ade_core::{AgentStatus, SessionId, TaskSession};

use super::Cockpit;
use super::review::{GitAction, Reviews};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GitWork {
    Merge,
    Commit,
    Push,
    Discard,
}

impl GitAction {
    pub(super) fn work(&self) -> Option<GitWork> {
        match self {
            GitAction::Commit(_) => Some(GitWork::Commit),
            GitAction::Push | GitAction::OpenPr | GitAction::SetServer(_) => Some(GitWork::Push),
            GitAction::Get
            | GitAction::GetTheBase(_)
            | GitAction::MergeHere(_)
            | GitAction::MeetTheBase(_)
            | GitAction::FinishTheMerge
            | GitAction::GiveUpTheMerge
            | GitAction::BringIn(_)
            | GitAction::JoinIn(_) => Some(GitWork::Merge),
            GitAction::DiscardAll(_) => Some(GitWork::Discard),
            GitAction::Introduce { then, .. } => then.as_deref().and_then(GitAction::work),
            GitAction::Stage(_)
            | GitAction::Unstage(_)
            | GitAction::RevertHunk { .. }
            | GitAction::Discard(_)
            | GitAction::TakeASide { .. }
            | GitAction::BeginBranch(_) => None,
        }
    }
}

impl Reviews {
    fn is_busy(&self, root: &Path) -> bool {
        self.busy.iter().any(|(busy, _)| busy == root)
    }

    pub(super) fn begin(&mut self, root: &Path, work: Option<GitWork>) -> bool {
        if self.is_busy(root) {
            return false;
        }
        self.busy.push((root.to_owned(), work));
        true
    }
}

impl Cockpit {
    pub(crate) fn begin_review(&mut self, root: &Path, work: Option<GitWork>) -> bool {
        self.reviews.begin(root, work)
    }

    pub(crate) fn someone_works_beside(&self, session: &TaskSession) -> bool {
        let known = self.state.sessions().iter();
        let mut here = known.filter(|known| known.project_root == session.project_root);
        here.any(|known| known.agent_status == AgentStatus::Working)
    }

    pub fn git_busy(&self, session: SessionId) -> bool {
        self.state
            .session(session)
            .is_some_and(|session| self.reviews.is_busy(&session.project_root))
    }

    pub fn git_at_work(&self) -> Vec<GitWork> {
        let busy = self.reviews.busy.iter();
        busy.filter_map(|(_, work)| *work).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_can_stay_half_done_is_work_and_a_moment_of_git_is_not() {
        let push = || Box::new(GitAction::Push);
        let named = |then| GitAction::Introduce {
            name: "Anna".to_owned(),
            email: "anna@shop.dev".to_owned(),
            then,
        };
        for (action, work) in [
            (GitAction::Commit("Total".to_owned()), Some(GitWork::Commit)),
            (GitAction::Push, Some(GitWork::Push)),
            (GitAction::OpenPr, Some(GitWork::Push)),
            (GitAction::BringIn(push()), Some(GitWork::Merge)),
            (GitAction::JoinIn(push()), Some(GitWork::Merge)),
            (named(Some(push())), Some(GitWork::Push)),
            (named(None), None),
            (GitAction::DiscardAll(Vec::new()), Some(GitWork::Discard)),
            (GitAction::Stage("cart.rs".to_owned()), None),
        ] {
            assert_eq!(action.work(), work, "{action:?}");
        }
    }
}
