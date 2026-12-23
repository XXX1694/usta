use ade_git::CommitId;
use gpui_kit::ElementId;

use super::scoped;

pub const COMMITS: &str = "commits";
pub const COMMITS_KEYS: &str = "commits-keys";
pub const COMMITS_SCROLL: &str = "commits-scroll";
pub const COMMITS_HEAD: &str = "commits-head";
pub const COMMITS_FOLD: &str = "commits-fold";
pub const COMMITS_BORDER: &str = "commits-border";
pub const COMMITS_TABS: &str = "commits-tabs";
pub const COMMITS_MORE: &str = "commits-more";
pub const COMMITS_DISTANCE: &str = "commits-distance";
pub const COMMITS_SET_UP_GIT: &str = "commits-set-up-git";
pub const COMMITS_EMPTY: &str = "commits-empty";
pub const COMMIT_PAGE: &str = "commit-page";
pub const COMMIT_HEAD: &str = "commit-head";
pub const COMMIT_CLOSE: &str = "commit-close";
pub const COMMIT_COPY: &str = "commit-copy";
pub const COMMIT_ON_GITHUB: &str = "commit-on-github";
pub const COMMIT_BRANCH: &str = "commit-branch";
pub const COMMIT_SESSION: &str = "commit-session";
pub const COMMIT_MAKER: &str = "commit-maker";
pub const COMMIT_FILES: &str = "commit-files";
pub const COMMIT_WORDS: &str = "commit-words";

pub fn commit(id: CommitId) -> ElementId {
    scoped("commit", id.to_string())
}

pub fn commit_names(id: CommitId) -> ElementId {
    scoped("commit-names", id.to_string())
}

pub fn commit_file(path: &str) -> ElementId {
    scoped("commit-file", path.to_owned())
}

pub fn commit_file_name(path: &str) -> ElementId {
    scoped("commit-file-name", path.to_owned())
}
