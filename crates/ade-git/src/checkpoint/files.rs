use std::collections::{BTreeMap, HashMap, HashSet};
use std::fs::{self, File};
use std::os::unix::fs::PermissionsExt as _;
use std::path::{Path, PathBuf};

use crate::error::GitError;
use crate::run::Git;

const LARGEST_FILE: u64 = 32 * 1024 * 1024;
const MOST_NEW_BYTES: u64 = 512 * 1024 * 1024;
const MOST_NEW_FILES: usize = 20_000;
const MOST_IGNORED: usize = 5_000;
const MOST_MODES: usize = 5_000;
const USUAL_MODES: [u32; 2] = [0o644, 0o755];

#[derive(Debug, Default)]
pub(super) struct Seen {
    pub(super) taken: Vec<String>,
    pub(super) left_out: Vec<String>,
    pub(super) modes: BTreeMap<String, u32>,
}

pub(super) fn listed(bytes: &[u8]) -> Vec<String> {
    bytes
        .split(|byte| *byte == 0)
        .filter(|path| !path.is_empty())
        .map(|path| String::from_utf8_lossy(path).into_owned())
        .collect()
}

pub(super) fn covers(place: &str, path: &str) -> bool {
    match place.strip_suffix('/') {
        Some(folder) => path == folder || path.starts_with(place),
        None => path == place,
    }
}

pub(super) struct Links<'a> {
    root: &'a Path,
    known: HashMap<PathBuf, bool>,
}

impl<'a> Links<'a> {
    pub(super) fn under(root: &'a Path) -> Self {
        Self {
            root,
            known: HashMap::new(),
        }
    }

    pub(super) fn lead_to(&mut self, path: &str) -> bool {
        self.is_beyond(Path::new(path).parent())
    }

    fn is_beyond(&mut self, folder: Option<&Path>) -> bool {
        let Some(folder) = folder.filter(|folder| !folder.as_os_str().is_empty()) else {
            return false;
        };
        if let Some(known) = self.known.get(folder) {
            return *known;
        }
        let about = fs::symlink_metadata(self.root.join(folder));
        let is_beyond =
            about.is_ok_and(|about| about.is_symlink()) || self.is_beyond(folder.parent());
        self.known.insert(folder.to_path_buf(), is_beyond);
        is_beyond
    }
}

pub(super) fn seen_by_git(root: &Path) -> Result<Seen, GitError> {
    let git = Git::at(root);
    let tracked = listed(&git.run(&["ls-files", "-z", "--cached"])?);
    let others = listed(&git.run(&["ls-files", "-z", "--others", "--exclude-standard"])?);
    let mut seen = Seen::default();
    let mut links = Links::under(root);
    let mut known = HashSet::new();
    let (mut new_files, mut new_bytes) = (0_usize, 0_u64);
    let all = tracked
        .into_iter()
        .map(|path| (path, false))
        .chain(others.into_iter().map(|path| (path, true)));
    for (path, is_new) in all {
        let Ok(about) = fs::symlink_metadata(root.join(&path)) else {
            continue;
        };
        if !known.insert(path.clone()) || links.lead_to(&path) {
            continue;
        }
        if about.is_dir() {
            seen.left_out
                .push(format!("{}/", path.trim_end_matches('/')));
        } else if about.is_symlink() || (about.is_file() && about.len() <= LARGEST_FILE) {
            if is_new {
                new_files += 1;
                new_bytes = new_bytes.saturating_add(about.len());
            }
            let mode = about.permissions().mode() & 0o777;
            if about.is_file() && !USUAL_MODES.contains(&mode) && seen.modes.len() < MOST_MODES {
                seen.modes.insert(path.clone(), mode);
            }
            seen.taken.push(path);
        } else {
            seen.left_out.push(path);
        }
    }
    if new_bytes > MOST_NEW_BYTES || new_files > MOST_NEW_FILES {
        return Err(GitError::TooMuchToKeep {
            files: new_files,
            megabytes: new_bytes / (1024 * 1024),
        });
    }
    Ok(seen)
}

pub(super) fn ignored_by_git(root: &Path) -> Result<Option<Vec<String>>, GitError> {
    let list = [
        "ls-files",
        "-z",
        "--others",
        "--ignored",
        "--exclude-standard",
        "--directory",
    ];
    let ignored = listed(&Git::at(root).run(&list)?);
    Ok((ignored.len() <= MOST_IGNORED).then_some(ignored))
}

impl Seen {
    pub(super) fn without_the_unreadable(mut self, root: &Path) -> Self {
        let (readable, not): (Vec<String>, Vec<String>) =
            self.taken.into_iter().partition(|path| {
                let file = root.join(path);
                let is_link = fs::symlink_metadata(&file).is_ok_and(|about| about.is_symlink());
                is_link || File::open(file).is_ok()
            });
        self.taken = readable;
        self.left_out.extend(not);
        self
    }
}

pub(super) fn files_in(folder: &Path, root: &Path, found: &mut Vec<String>) {
    let Ok(entries) = fs::read_dir(folder) else {
        found.push(shown(folder, root));
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if entry.file_type().is_ok_and(|kind| kind.is_dir()) {
            files_in(&path, root, found);
        } else {
            found.push(shown(&path, root));
        }
    }
}

fn shown(path: &Path, root: &Path) -> String {
    path.strip_prefix(root)
        .unwrap_or(path)
        .to_string_lossy()
        .into_owned()
}
