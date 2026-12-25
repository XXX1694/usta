mod within;

use std::fs;
use std::path::{Path, PathBuf};

use ade_core::veil::{Reading, Values};

pub use ade_core::is_private;

use crate::error::GitError;
use crate::include::{HIDDEN, is_a_folder, paths_in};
use crate::repo;
use crate::run::Git;

pub(crate) const SECRETS: [&str; 3] = [".env", ".env.*", "!.env.example"];
const SEEN: [&str; 5] = [
    "ls-files",
    "-z",
    "--cached",
    "--others",
    "--exclude-standard",
];
const MOST_FILES: usize = 200;
const LARGEST: u64 = 2 * 1024 * 1024;

pub fn secrets_of(folder: &Path) -> Values {
    let Ok((root, project)) = houses(folder) else {
        return secrets_in(beside(folder));
    };
    let places = [Some(root), project].into_iter().flatten();
    let learned: Vec<Values> = places
        .map(|place| secrets_in(private_files(&place).unwrap_or_else(|_| beside(&place))))
        .collect();
    Values::together(&learned)
}

pub fn read_secrets(file: &Path) -> Reading {
    let is_small = fs::metadata(file).is_ok_and(|about| about.len() <= LARGEST);
    let text = is_small.then(|| fs::read(file).ok()).flatten();
    let text = text.filter(|text| !text.contains(&0));
    text.map_or_else(Reading::default, |text| {
        Reading::of(&String::from_utf8_lossy(&text))
    })
}

pub fn secrets_in(files: impl IntoIterator<Item = PathBuf>) -> Values {
    let small = files.into_iter().filter(|file| {
        fs::metadata(file).is_ok_and(|about| about.is_file() && about.len() <= LARGEST)
    });
    let texts = small
        .take(MOST_FILES)
        .filter_map(|file| fs::read(file).ok());
    let texts = texts.filter(|text| !text.contains(&0));
    Values::written_in(texts.map(|text| String::from_utf8_lossy(&text).into_owned()))
}

fn houses(folder: &Path) -> Result<(PathBuf, Option<PathBuf>), GitError> {
    let repo = repo::open(folder)?;
    let common = repo::common_dir(&repo)?;
    let is_a_copy = repo::git_dir(&repo)? != common && common.ends_with(".git");
    let project = common.parent().filter(|_| is_a_copy);
    Ok((repo::root(&repo)?, project.map(Path::to_path_buf)))
}

fn private_files(folder: &Path) -> Result<Vec<PathBuf>, GitError> {
    let git = Git::at(folder);
    let hidden = paths_in(&git.run(&HIDDEN)?);
    let (folders, mut paths): (Vec<PathBuf>, Vec<PathBuf>) =
        hidden.into_iter().partition(|path| is_a_folder(path));
    paths.extend(paths_in(&git.run(&SEEN)?));
    paths.retain(|path| is_private(&path.to_string_lossy()));
    paths.sort_unstable();
    paths.dedup();
    paths.extend(within::private_within(folder, &folders));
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
