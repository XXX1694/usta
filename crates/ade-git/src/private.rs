use std::fs;
use std::path::{Path, PathBuf};

use ade_core::veil::Values;

pub use ade_core::is_private;

use crate::error::GitError;
use crate::include::{HIDDEN, is_a_folder, paths_in};
use crate::repo;
use crate::run::Git;
use crate::snapshot::{self, ChangeKind};

pub(crate) const SECRETS: [&str; 3] = [".env", ".env.*", "!.env.example"];
const SEEN: [&str; 5] = [
    "ls-files",
    "-z",
    "--cached",
    "--others",
    "--exclude-standard",
];
const MOST_FILES: usize = 60;
const LARGEST: u64 = 256 * 1024;

pub fn secrets_of(folder: &Path) -> Values {
    let files = private_files(folder).unwrap_or_else(|_| beside(folder));
    let small = files.into_iter().filter(|file| {
        fs::metadata(file).is_ok_and(|about| about.is_file() && about.len() <= LARGEST)
    });
    let texts = small
        .take(MOST_FILES)
        .filter_map(|file| fs::read_to_string(file).ok());
    Values::written_in(texts)
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Unkept {
    pub staged: Vec<String>,
    pub changed: Vec<String>,
    pub new: Vec<String>,
}

pub fn secrets_unkept(folder: &Path) -> Result<Unkept, GitError> {
    let mut found = Unkept::default();
    for file in snapshot::statuses(&repo::open(folder)?)? {
        if !is_private(&file.path) {
            continue;
        }
        let stands = |kind: Option<ChangeKind>| kind.is_some_and(|it| it != ChangeKind::Deleted);
        let (is_staged, is_changed) = (stands(file.staged), stands(file.unstaged));
        if is_staged {
            found.staged.push(file.path);
        } else if file.is_untracked() {
            found.new.push(file.path);
        } else if is_changed {
            found.changed.push(file.path);
        }
    }
    Ok(found)
}

fn private_files(folder: &Path) -> Result<Vec<PathBuf>, GitError> {
    let git = Git::at(folder);
    let mut paths = paths_in(&git.run(&HIDDEN)?);
    paths.extend(paths_in(&git.run(&SEEN)?));
    paths.retain(|path| !is_a_folder(path) && is_private(&path.to_string_lossy()));
    paths.sort_unstable();
    paths.dedup();
    Ok(paths.into_iter().map(|path| folder.join(path)).collect())
}

fn beside(folder: &Path) -> Vec<PathBuf> {
    let entries = fs::read_dir(folder).into_iter().flatten().flatten();
    let files = entries.map(|entry| entry.path());
    files
        .filter(|file| {
            let name = file.file_name().unwrap_or_default();
            is_private(&name.to_string_lossy())
        })
        .collect()
}
