use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};

use ignore::{DirEntry, WalkBuilder, WalkState};

const THREADS: usize = 8;
const MOST_FILES: usize = 400_000;
const REPOSITORY: &str = ".git";
const OF_THE_FINDER: &str = ".DS_Store";

#[derive(Debug, Default)]
pub struct Files {
    pub root: PathBuf,
    pub paths: Vec<String>,
    pub is_cut: bool,
}

struct Handful<'a> {
    paths: Vec<String>,
    all: &'a Mutex<Vec<String>>,
}

impl Drop for Handful<'_> {
    fn drop(&mut self) {
        if let Ok(mut all) = self.all.lock() {
            all.append(&mut self.paths);
        }
    }
}

pub(crate) fn walk(root: &Path, with_ignored: bool) -> WalkBuilder {
    let mut walk = WalkBuilder::new(root);
    walk.standard_filters(false)
        .hidden(false)
        .parents(!with_ignored)
        .git_ignore(!with_ignored)
        .git_exclude(!with_ignored)
        .git_global(!with_ignored)
        .ignore(!with_ignored)
        .require_git(false)
        .follow_links(false)
        .threads(THREADS)
        .filter_entry(|entry| entry.file_name() != REPOSITORY);
    walk
}

impl Files {
    pub fn under(root: &Path) -> Self {
        Self::found(root, false)
    }

    pub fn with_ignored(root: &Path) -> Self {
        Self::found(root, true)
    }

    fn found(root: &Path, with_ignored: bool) -> Self {
        let (all, count) = (Mutex::new(Vec::new()), AtomicUsize::new(0));
        walk(root, with_ignored).build_parallel().run(|| {
            let mut handful = Handful {
                paths: Vec::new(),
                all: &all,
            };
            let count = &count;
            Box::new(move |entry| {
                let Some(path) = entry.ok().and_then(|entry| file_in(root, &entry)) else {
                    return WalkState::Continue;
                };
                handful.paths.push(path);
                match count.fetch_add(1, Ordering::Relaxed) < MOST_FILES {
                    true => WalkState::Continue,
                    false => WalkState::Quit,
                }
            })
        });
        let mut paths = all.into_inner().unwrap_or_default();
        paths.sort_unstable();
        Self {
            root: root.to_owned(),
            is_cut: paths.len() > MOST_FILES,
            paths,
        }
    }
}

pub(crate) fn file_in(root: &Path, entry: &DirEntry) -> Option<String> {
    let is_folder = entry.file_type().is_none_or(|kind| kind.is_dir());
    if is_folder || entry.file_name() == OF_THE_FINDER {
        return None;
    }
    let path = entry.path().strip_prefix(root).ok()?;
    path.to_str().map(str::to_owned)
}
