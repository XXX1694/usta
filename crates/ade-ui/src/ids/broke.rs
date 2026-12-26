use gpui_kit::ElementId;

use super::scoped;

pub const BROKE: &str = "broke";
pub const BROKE_SIGN: &str = "broke-sign";
pub const BROKE_FOUND: &str = "broke-found";
pub const BROKE_FIND: &str = "broke-find";
pub const BROKE_BASES: &str = "broke-bases";
pub const BROKE_STOP: &str = "broke-stop";
pub const BROKE_TRACK: &str = "broke-track";
pub const BROKE_HEADLINE: &str = "broke-headline";
pub const BROKE_LEGEND: &str = "broke-legend";
pub const BROKE_BACK: &str = "broke-back";
pub const BROKE_EDITS: &str = "broke-edits";
pub const BROKE_AGAIN: &str = "broke-again";
pub const BROKE_CLOSE: &str = "broke-close";
pub const BROKE_DIFF: &str = "broke-diff";
pub const BROKE_DIFF_LIST: &str = "broke-diff-list";
pub const BROKE_DIFF_CLOSE: &str = "broke-diff-close";

pub fn broke_place(at: usize) -> ElementId {
    scoped("broke-place", at.to_string())
}
