use std::path::Path;

use gpui_kit::ElementId;

use super::scoped;

pub const CODE_PAGE: &str = "code-page";
pub const CODE_TABS: &str = "code-tabs";
pub const CODE_LEFT: &str = "code-left";
pub const CODE_RIGHT: &str = "code-right";
pub const CODE_MORE_TABS: &str = "code-more-tabs";
pub const CODE_TO_CHAT: &str = "code-to-chat";
pub const CODE_PATH: &str = "code-path";
pub const CODE_VIM: &str = "code-vim";
pub const CODE_REASON: &str = "code-reason";
pub const CODE_PLACE_BEFORE: &str = "code-place-before";
pub const CODE_PLACE_AFTER: &str = "code-place-after";
pub const CODE_NOTHING: &str = "code-nothing";
pub const CODE_OPEN_FILE: &str = "code-open-file";

pub const FILES: &str = "files";
pub const FILES_GONE: &str = "files-gone";
pub const FILES_LIST: &str = "files-list";
pub const FILES_FILTER: &str = "files-filter";
pub const FILES_FILTER_CLEAR: &str = "files-filter-clear";
pub const FILES_WITH_IGNORED: &str = "files-with-ignored";
pub const FILES_FIRST: &str = "files-first";
pub const FILES_NAME: &str = "files-name";
pub const FILES_UNDO: &str = "files-undo";
pub const FILES_TOLD: &str = "files-told";
pub const FILES_ADD: &str = "files-add";
pub const FLOOR_FILES: &str = "floor-files";
pub const FLOOR_COMMITS: &str = "floor-commits";

pub const CODE_CHANGE: &str = "code-change-was";
pub const CODE_CHANGE_BACK: &str = "code-change-back";
pub const CODE_CHANGE_LEAVE: &str = "code-change-leave";

pub const CODE_SAYING: &str = "code-saying";
pub const CODE_MISTAKES: &str = "code-mistakes";

pub const CODE_OFFERS: &str = "code-offers";
pub const CODE_REMEDIES: &str = "code-remedies";
pub const CODE_FOLLOW: &str = "code-follow";
pub const CODE_NAMING: &str = "code-naming";
pub const CODE_RENAME: &str = "code-rename";

pub const MERGE_BAR: &str = "merge-bar";
pub const MERGE_SETTLED: &str = "merge-settled";
pub const MERGE_THREE: &str = "merge-three";
pub const MERGE_OURS_SIDE: &str = "merge-ours-side";
pub const MERGE_THEIR_SIDE: &str = "merge-their-side";
pub const MERGE_ALL_MINE: &str = "merge-all-mine";
pub const MERGE_ALL_THEIRS: &str = "merge-all-theirs";
pub const MERGE_PLACE: &str = "merge-place";
pub const MERGE_MINE: &str = "merge-mine";
pub const MERGE_THEIRS: &str = "merge-theirs";
pub const MERGE_BOTH: &str = "merge-both";
pub const MERGE_NEXT_FILE: &str = "merge-next-file";
pub const MERGE_ASK: &str = "merge-ask";
pub const MERGE_GIVE_UP: &str = "merge-give-up";
pub const MERGE_FINISH: &str = "merge-finish";

pub fn code_remedy(at: usize) -> ElementId {
    scoped("code-remedy", at.to_string())
}

pub fn code_offer(at: usize) -> ElementId {
    scoped("code-offer", at.to_string())
}

pub const HUNT: &str = "hunt";
pub const HUNT_TAB: &str = "hunt-tab";
pub const HUNT_CLOSE: &str = "hunt-close";
pub const HUNT_WORDS: &str = "hunt-words";
pub const HUNT_INSTEAD: &str = "hunt-instead";
pub const HUNT_ONLY: &str = "hunt-only";
pub const HUNT_EXCEPT: &str = "hunt-except";
pub const HUNT_CASE: &str = "hunt-case";
pub const HUNT_WHOLE: &str = "hunt-whole";
pub const HUNT_EXPRESSION: &str = "hunt-expression";
pub const HUNT_WHERE: &str = "hunt-where";
pub const HUNT_REPLACE: &str = "hunt-replace";
pub const HUNT_SWAP: &str = "hunt-swap";
pub const HUNT_COUNT: &str = "hunt-count";
pub const HUNT_LIST: &str = "hunt-list";
pub const HUNT_FOCUS: &str = "hunt-focus";

pub fn hunt_row(at: usize) -> ElementId {
    scoped("hunt-row", at.to_string())
}

pub fn hunt_tick(at: usize) -> ElementId {
    scoped("hunt-tick", at.to_string())
}

pub const FIND: &str = "find";
pub const FIND_WORDS: &str = "find-words";
pub const FIND_INSTEAD: &str = "find-instead";
pub const FIND_CASE: &str = "find-case";
pub const FIND_WHOLE: &str = "find-whole";
pub const FIND_EXPRESSION: &str = "find-expression";
pub const FIND_BEFORE: &str = "find-before";
pub const FIND_AFTER: &str = "find-after";
pub const FIND_CLOSE: &str = "find-close";
pub const FIND_REPLACE: &str = "find-replace";
pub const FIND_REPLACE_ALL: &str = "find-replace-all";

pub fn code_change(path: &Path, old: usize, new: usize) -> ElementId {
    scoped("code-change", format!("{}#{old}-{new}", path.display()))
}

pub fn file_row(path: &Path) -> ElementId {
    scoped("file-row", path.display().to_string())
}

pub fn file_mark(path: &Path) -> ElementId {
    scoped("file-mark", path.display().to_string())
}

pub fn code_changed_mark(path: &str) -> ElementId {
    scoped("code-changed-mark", path.to_owned())
}

pub fn code_tab(path: &Path) -> ElementId {
    scoped("code-tab", path.display().to_string())
}

pub fn code_tab_menu(path: &Path) -> ElementId {
    scoped("code-tab-menu", path.display().to_string())
}

pub fn code_tab_folder(path: &Path) -> ElementId {
    scoped("code-tab-folder", path.display().to_string())
}

pub fn code_close(path: &Path) -> ElementId {
    scoped("code-close", path.display().to_string())
}

pub fn code_changed(path: &str) -> ElementId {
    scoped("code-changed", path.to_owned())
}

pub fn code_site(place: &str, part: &str) -> ElementId {
    scoped("code-site", format!("{place}/{part}"))
}

pub fn merge_drops(place: &str, side: &str) -> ElementId {
    scoped("merge-drops", format!("{place}/{side}"))
}

pub fn code_act(place: usize) -> ElementId {
    scoped("code-act", place.to_string())
}
