use std::path::Path;

use gpui_kit::{ElementId, SharedString};

pub const WORKTREES: &str = "worktrees";
pub const WORKTREES_LIMIT: &str = "worktrees-limit";
pub const WORKTREES_TIDY: &str = "worktrees-tidy";
pub const WORKTREES_ALONG: &str = "worktrees-along";
pub const WORKTREES_BRING: &str = "worktrees-bring";
pub const WORKTREES_NONE: &str = "worktrees-none";
pub const WORKTREES_REFRESH: &str = "worktrees-refresh";
pub const LEFT_BEHIND: &str = "left-behind";

pub fn worktree(index: u8) -> ElementId {
    ElementId::from(("worktree", usize::from(index)))
}
pub fn worktree_merge(index: u8) -> ElementId {
    ElementId::from(("worktree-merge", usize::from(index)))
}

pub fn worktree_remove(index: u8) -> ElementId {
    ElementId::from(("worktree-remove", usize::from(index)))
}

pub fn taken_out(path: &Path) -> ElementId {
    ElementId::from(SharedString::from(format!("taken-out-{}", path.display())))
}

pub fn taken_out_shown(path: &Path) -> ElementId {
    ElementId::from(SharedString::from(format!(
        "taken-out-shown-{}",
        path.display()
    )))
}
