use std::cmp::Ordering;
use std::fs::{self, DirEntry};
use std::path::{Path, PathBuf};
use std::sync::Arc;

mod acts;
mod bin;
mod rules;

pub use acts::{BadName, NotMade, check_name, count_files, create_file, create_folder, rename};
pub use bin::{Binned, into_the_bin, out_of_the_bin};
use rules::Rules;

use crate::error::FileError;

const NEVER_SHOWN: [&str; 2] = [".git", ".DS_Store"];
const DEEPEST_CHAIN: usize = 16;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Entry {
    pub name: Arc<str>,
    pub path: Arc<Path>,
    pub is_folder: bool,
    pub is_ignored: bool,
    pub leads_to: Option<PathBuf>,
}

pub fn read_folder(root: &Path, folder: &Path) -> Result<Vec<Entry>, FileError> {
    let rules = Rules::of(root, folder);
    let entry = |found: DirEntry| {
        let name = found.file_name().to_string_lossy().into_owned();
        if NEVER_SHOWN.contains(&name.as_str()) {
            return None;
        }
        let path = found.path();
        let leads_to = fs::read_link(&path).ok();
        let is_folder = match leads_to {
            Some(_) => path.is_dir(),
            None => found.file_type().is_ok_and(|kind| kind.is_dir()),
        };
        let is_ignored = rules.ignore(&path, is_folder);
        let (name, path) = match is_folder && !is_ignored && leads_to.is_none() {
            true => with_lonely_folders(name, path),
            false => (name, path),
        };
        Some(Entry {
            name: name.into(),
            path: path.into(),
            is_folder,
            is_ignored,
            leads_to,
        })
    };
    let found = fs::read_dir(folder)?;
    let mut entries: Vec<Entry> = found.flatten().filter_map(entry).collect();
    entries.sort_by(in_order);
    Ok(entries)
}

fn with_lonely_folders(mut name: String, mut path: PathBuf) -> (String, PathBuf) {
    for _ in 0..DEEPEST_CHAIN {
        let Some(only) = the_only_folder_in(&path) else {
            break;
        };
        name = format!("{name}/{}", only.file_name().to_string_lossy());
        path = only.path();
    }
    (name, path)
}

fn the_only_folder_in(folder: &Path) -> Option<DirEntry> {
    let is_shown = |entry: &DirEntry| {
        let name = entry.file_name();
        !NEVER_SHOWN.iter().any(|hidden| name == *hidden)
    };
    let mut inside = fs::read_dir(folder).ok()?.flatten().filter(is_shown);
    let only = inside.next().filter(|_| inside.next().is_none())?;
    let is_folder = only.file_type().is_ok_and(|kind| kind.is_dir());
    is_folder.then_some(only)
}

fn in_order(one: &Entry, other: &Entry) -> Ordering {
    let folders_first = other.is_folder.cmp(&one.is_folder);
    folders_first.then_with(|| by_name(&one.name, &other.name))
}

pub fn by_name(one: &str, other: &str) -> Ordering {
    let (mut left, mut right) = (one, other);
    loop {
        let ((first, more), (second, rest)) = match (piece(left), piece(right)) {
            (Some(first), Some(second)) => (first, second),
            (None, None) => return one.cmp(other),
            (None, Some(_)) => return Ordering::Less,
            (Some(_), None) => return Ordering::Greater,
        };
        let compared = match (number(first), number(second)) {
            (Some(first), Some(second)) => {
                let length = first.len().cmp(&second.len());
                length.then_with(|| first.cmp(second))
            }
            _ => first.to_lowercase().cmp(&second.to_lowercase()),
        };
        if compared != Ordering::Equal {
            return compared;
        }
        (left, right) = (more, rest);
    }
}

fn piece(text: &str) -> Option<(&str, &str)> {
    let is_number = text.chars().next()?.is_ascii_digit();
    let end = text
        .find(|letter: char| letter.is_ascii_digit() != is_number)
        .unwrap_or(text.len());
    Some(text.split_at(end))
}

fn number(piece: &str) -> Option<&str> {
    let is_number = piece.starts_with(|letter: char| letter.is_ascii_digit());
    is_number.then(|| piece.trim_start_matches('0'))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_stand_in_the_order_of_a_person() {
        let mut names = [
            "file10.rs",
            "File2.rs",
            "file2.txt",
            "file02.rs",
            "яблоко",
            "Ягода",
            "a",
            "B",
            "",
        ];
        names.sort_by(|one, other| by_name(one, other));
        let wanted = [
            "",
            "a",
            "B",
            "File2.rs",
            "file02.rs",
            "file2.txt",
            "file10.rs",
            "яблоко",
            "Ягода",
        ];
        assert_eq!(names, wanted);
    }
}
