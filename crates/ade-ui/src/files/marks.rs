use std::collections::HashMap;
use std::path::Path;

use ade_git::{ChangeKind, FileStatus};
use ade_words as say;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Mark {
    Modified,
    Renamed,
    Added,
    Deleted,
    Conflicted,
}

#[derive(Debug, Default, PartialEq, Eq)]
pub struct Marks {
    files: HashMap<String, Mark>,
    folders: HashMap<String, usize>,
}

impl Mark {
    fn of(status: &FileStatus) -> Self {
        if status.is_conflicted() {
            return Mark::Conflicted;
        }
        let kinds = [status.unstaged, status.staged];
        let has = |wanted: ChangeKind| kinds.contains(&Some(wanted));
        if has(ChangeKind::Deleted) {
            Mark::Deleted
        } else if has(ChangeKind::Added) || has(ChangeKind::Untracked) {
            Mark::Added
        } else if has(ChangeKind::Renamed) {
            Mark::Renamed
        } else {
            Mark::Modified
        }
    }

    pub fn letter(self) -> &'static str {
        match self {
            Mark::Modified => "M",
            Mark::Renamed => "R",
            Mark::Added => "A",
            Mark::Deleted => "D",
            Mark::Conflicted => "!",
        }
    }

    pub fn spoken(self) -> &'static str {
        match self {
            Mark::Modified => say::code::is_modified(),
            Mark::Renamed => say::code::is_renamed(),
            Mark::Added => say::code::is_new(),
            Mark::Deleted => say::code::is_deleted(),
            Mark::Conflicted => say::code::is_conflicted(),
        }
    }
}

impl Marks {
    pub fn of(files: &[FileStatus]) -> Self {
        let mut marks = Marks::default();
        for status in files {
            let path = status.path.trim_end_matches('/');
            marks.files.insert(path.to_owned(), Mark::of(status));
            let folders = Path::new(path).ancestors().skip(1);
            for folder in folders.filter_map(Path::to_str).filter(|it| !it.is_empty()) {
                *marks.folders.entry(folder.to_owned()).or_default() += 1;
            }
        }
        marks
    }

    pub fn file(&self, path: &str) -> Option<Mark> {
        let itself = self.files.get(path).copied();
        itself.or_else(|| {
            let folders = Path::new(path).ancestors().skip(1);
            let mut folders = folders.filter_map(Path::to_str);
            let new = folders.any(|folder| self.files.get(folder) == Some(&Mark::Added));
            new.then_some(Mark::Added)
        })
    }

    pub fn folder(&self, path: &str) -> usize {
        self.folders.get(path).copied().unwrap_or(0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn status(path: &str, staged: Option<ChangeKind>, unstaged: Option<ChangeKind>) -> FileStatus {
        FileStatus {
            path: path.to_owned(),
            old_path: None,
            staged,
            unstaged,
        }
    }

    #[test]
    fn a_folder_counts_what_changed_in_it() {
        use ChangeKind::{Added, Conflicted, Deleted, Modified, Renamed, Untracked};
        let marks = Marks::of(&[
            status("lib/split/split.dart", Some(Added), Some(Modified)),
            status("lib/split/sheet.dart", None, Some(Modified)),
            status("lib/main.dart", Some(Renamed), None),
            status("a.md", None, Some(Deleted)),
            status("b.md", None, Some(Conflicted)),
            status("new/", None, Some(Untracked)),
        ]);
        for (path, wanted) in [
            ("lib/split/split.dart", Some(Mark::Added)),
            ("lib/split/sheet.dart", Some(Mark::Modified)),
            ("lib/main.dart", Some(Mark::Renamed)),
            ("a.md", Some(Mark::Deleted)),
            ("b.md", Some(Mark::Conflicted)),
            ("new/deep/x.dart", Some(Mark::Added)),
            ("c.md", None),
        ] {
            assert_eq!(marks.file(path), wanted, "{path}");
        }
        assert_eq!((marks.folder("lib"), marks.folder("lib/split")), (3, 2));
        assert_eq!(marks.folder("test"), 0);
    }
}
