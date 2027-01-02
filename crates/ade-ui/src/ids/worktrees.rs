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
pub const BASES_SWITCH: &str = "bases-switch";
pub const BASES_SWITCH_ITSELF: &str = "bases-switch-itself";
pub const BASES_CHANGED: &str = "bases-changed";
pub const BASES_AGAIN: &str = "bases-again";

pub fn base(name: &str) -> ElementId {
    ElementId::from(SharedString::from(format!("base-{name}")))
}

pub fn unsure_base(variable: &str) -> ElementId {
    ElementId::from(SharedString::from(format!("unsure-base-{variable}")))
}

pub fn worktree(index: u8) -> ElementId {
    ElementId::from(("worktree", usize::from(index)))
}
pub fn worktree_merge(index: u8) -> ElementId {
    ElementId::from(("worktree-merge", usize::from(index)))
}

pub fn worktree_opens(index: u8) -> ElementId {
    ElementId::from(("worktree-opens", usize::from(index)))
}

pub fn worktree_told(index: u8) -> ElementId {
    ElementId::from(("worktree-told", usize::from(index)))
}

pub fn worktree_session(index: u8) -> ElementId {
    ElementId::from(("worktree-session", usize::from(index)))
}

pub fn worktree_folder(index: u8) -> ElementId {
    ElementId::from(("worktree-folder", usize::from(index)))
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
