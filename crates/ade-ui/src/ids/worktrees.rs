use gpui_kit::ElementId;

pub const WORKTREES: &str = "worktrees";
pub const WORKTREES_LIMIT: &str = "worktrees-limit";
pub const WORKTREES_TIDY: &str = "worktrees-tidy";
pub const WORKTREES_NONE: &str = "worktrees-none";
pub const WORKTREES_REFRESH: &str = "worktrees-refresh";
pub const WORKTREES_PROBLEM: &str = "worktrees-problem";

pub fn worktree(index: u8) -> ElementId {
    ElementId::from(("worktree", usize::from(index)))
}
pub fn worktree_merge(index: u8) -> ElementId {
    ElementId::from(("worktree-merge", usize::from(index)))
}
