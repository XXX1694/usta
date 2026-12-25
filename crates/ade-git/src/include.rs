mod arrive;
mod place;
mod print;

use std::collections::{BTreeSet, HashSet};
use std::ffi::OsStr;
use std::fs::{self, OpenOptions};
use std::io::{ErrorKind, Write as _};
use std::os::unix::ffi::OsStrExt as _;
use std::path::{Path, PathBuf};

use gix::bstr::{BStr, ByteSlice as _};
use gix::glob::pattern::Case;
use gix::ignore::{Search, search::Ignore};

pub use arrive::{LeftOut, Why};
pub(crate) use arrive::{Place, arrive};
pub(crate) use place::{leads_out, leave_no_empty_folder};
pub(crate) use print::Print;

use crate::error::GitError;
use crate::private::is_private;
use crate::run::Git;

pub const LIST: &str = ".worktreeinclude";
const AMONG: [&str; 3] = ["check-ignore", "-z", "--stdin"];
pub(crate) const HIDDEN: [&str; 6] = [
    "ls-files",
    "-z",
    "--others",
    "--ignored",
    "--exclude-standard",
    "--directory",
];

pub fn stays_in_the_project(project: &Path) -> Result<Vec<String>, GitError> {
    if fs::symlink_metadata(project.join(LIST)).is_ok() {
        return Ok(Vec::new());
    }
    let hidden = paths_in(&Git::at(project).run(&HIDDEN)?);
    let names = hidden.iter().filter(|path| !is_a_folder(path));
    Ok(names
        .map(|path| path.to_string_lossy().into_owned())
        .filter(|path| is_private(path))
        .collect())
}

pub fn begin_list(project: &Path, names: &[String]) -> Result<(), GitError> {
    let lines: String = names.iter().map(|name| as_a_pattern(name) + "\n").collect();
    let begun = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(project.join(LIST))
        .and_then(|mut list| list.write_all(lines.as_bytes()));
    match begun {
        Err(error) if error.kind() == ErrorKind::AlreadyExists => Ok(()),
        begun => Ok(begun?),
    }
}

pub(crate) fn as_a_pattern(name: &str) -> String {
    let mut pattern = String::from("/");
    for letter in name.chars() {
        if ['\\', '*', '?', '['].contains(&letter) {
            pattern.push('\\');
        }
        pattern.push(letter);
    }
    if pattern.ends_with(' ') {
        pattern.insert(pattern.len() - 1, '\\');
    }
    pattern
}

pub(crate) fn files(project: &Path) -> Result<Vec<PathBuf>, GitError> {
    let list = match fs::read(project.join(LIST)) {
        Ok(list) => list,
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) => return Err(error.into()),
    };
    let git = Git::at(project);
    let from = format!("--exclude-from={LIST}");
    let found = git.run(&["ls-files", "-z", "--others", "--ignored", &from])?;
    let mut found = paths_in(&found);
    found.retain(|path| !is_a_folder(path));
    let hidden = ignored_among(&git, found.iter().map(PathBuf::as_path))?;
    let above: BTreeSet<&Path> = hidden.iter().flat_map(|path| folders_of(path)).collect();
    let closed = ignored_among(&git, above)?;
    let patterns = Patterns::read(&list)?;
    let mut files: Vec<PathBuf> = hidden
        .iter()
        .filter(|path| {
            let outermost = folders_of(path).filter(|folder| closed.contains(*folder));
            let outermost = outermost.last();
            outermost.is_none_or(|folder| patterns.name(folder, path))
        })
        .cloned()
        .collect();
    files.sort_unstable();
    Ok(files)
}

pub(crate) fn ignored_among<'a>(
    git: &Git<'_>,
    paths: impl IntoIterator<Item = &'a Path>,
) -> Result<HashSet<PathBuf>, GitError> {
    let mut asked = Vec::new();
    for path in paths {
        asked.extend_from_slice(path.as_os_str().as_bytes());
        asked.push(0);
    }
    if asked.is_empty() {
        return Ok(HashSet::new());
    }
    Ok(paths_in(&git.picks(&AMONG, asked)?).into_iter().collect())
}

fn folders_of(path: &Path) -> impl Iterator<Item = &Path> {
    let above = path.ancestors().skip(1);
    above.filter(|folder| !folder.as_os_str().is_empty())
}

pub(crate) fn is_a_folder(path: &Path) -> bool {
    path.as_os_str().as_bytes().ends_with(b"/")
}

pub(crate) fn paths_in(listing: &[u8]) -> Vec<PathBuf> {
    listing
        .split(|byte| *byte == 0)
        .filter(|path| !path.is_empty())
        .map(|path| PathBuf::from(OsStr::from_bytes(path)))
        .collect()
}

struct Patterns(Search);

impl Patterns {
    fn read(list: &[u8]) -> Result<Self, GitError> {
        let mut patterns = Search::default();
        patterns.add_patterns_buffer(list, LIST, None, Ignore::default())?;
        Ok(Self(patterns))
    }

    fn name(&self, folder: &Path, file: &Path) -> bool {
        let name = folder.file_name().unwrap_or_default().as_bytes();
        let inside = file.ancestors().take_while(|place| *place != folder);
        inside.chain([folder]).any(|place| {
            let path = BStr::new(place.as_os_str().as_bytes());
            let found =
                self.0
                    .pattern_matching_relative_path(path, Some(place != file), Case::Fold);
            found.is_some_and(|found| {
                !found.pattern.is_negative()
                    && (place == folder || leads_through(&found.pattern.text, name))
            })
        })
    }
}

fn leads_through(pattern: &[u8], folder: &[u8]) -> bool {
    let above = pattern
        .rfind_byte(b'/')
        .map_or(&b""[..], |at| &pattern[..at]);
    above
        .split(|byte| *byte == b'/')
        .any(|part| part.eq_ignore_ascii_case(folder))
}
