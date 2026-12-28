use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use ade_project::safe::leads_outside;

use super::SETTINGS;
use super::before::Excluded;
use super::plans::is_a_link;
use super::steps::{Does, Steps};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Line {
    Taken,
    NotThere,
    Kept,
}

pub(super) fn keeps_out(root: &Path, steps: &mut Steps) -> Option<Excluded> {
    let info = root.join(".git").join("info");
    if !info.is_dir() || mentions(&root.join(".gitignore")) {
        return None;
    }
    let exclude = info.join("exclude");
    if mentions(&exclude) || is_not_ours_to_write(root, &exclude) {
        return None;
    }
    let found = match fs::read_to_string(&exclude) {
        Ok(text) => Some(text),
        Err(error) if error.kind() == io::ErrorKind::NotFound => None,
        Err(_) => return None,
    };
    let mut text = found.clone().unwrap_or_default();
    let gap = !text.is_empty() && !text.ends_with('\n');
    if gap {
        text.push('\n');
    }
    text.push_str(SETTINGS);
    text.push('\n');
    let does = match found {
        Some(_) => Does::Changes,
        None => Does::Makes,
    };
    steps.puts(exclude, text, does);
    Some(Excluded {
        made: found.is_none(),
        gap,
    })
}

pub(super) fn lets_go(
    root: &Path,
    excluded: Option<Excluded>,
    a_copy_needs_it: bool,
    steps: &mut Steps,
) -> Line {
    let Some(excluded) = excluded else {
        return Line::NotThere;
    };
    let exclude = place(root);
    if is_not_ours_to_write(root, &exclude) {
        return Line::Kept;
    }
    let found = match fs::read_to_string(&exclude) {
        Ok(text) => text,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Line::NotThere,
        Err(_) => return Line::Kept,
    };
    let Some(without) = without_our_line(&found, excluded.gap) else {
        return Line::NotThere;
    };
    if a_copy_needs_it {
        return Line::Kept;
    }
    match excluded.made && without.is_empty() {
        true => steps.takes(exclude),
        false => steps.puts(exclude, without, Does::Changes),
    }
    Line::Taken
}

pub(super) fn holds_the_line(root: &Path) -> bool {
    let found = fs::read_to_string(place(root)).unwrap_or_default();
    found.lines().any(|line| line == SETTINGS)
}

fn is_not_ours_to_write(root: &Path, exclude: &Path) -> bool {
    is_a_link(exclude) || leads_outside(root, exclude)
}

fn place(root: &Path) -> PathBuf {
    root.join(".git").join("info").join("exclude")
}

fn without_our_line(text: &str, gap: bool) -> Option<String> {
    let mut at = 0;
    let line = text.split_inclusive('\n').find(|line| {
        let is_ours = line.strip_suffix('\n').unwrap_or(line) == SETTINGS;
        if !is_ours {
            at += line.len();
        }
        is_ours
    })?;
    let end = at + line.len();
    let is_last = end == text.len();
    let from = match gap && is_last && at > 0 {
        true => at - 1,
        false => at,
    };
    Some(format!("{}{}", &text[..from], &text[end..]))
}

pub(super) fn copies_of(root: &Path) -> Vec<PathBuf> {
    let Ok(copies) = fs::read_dir(root.join(".git").join("worktrees")) else {
        return Vec::new();
    };
    let mut found: Vec<PathBuf> = copies
        .flatten()
        .filter_map(|copy| {
            let its_git = fs::read_to_string(copy.path().join("gitdir")).unwrap_or_default();
            Path::new(its_git.trim()).parent().map(Path::to_path_buf)
        })
        .collect();
    found.sort();
    found
}

fn mentions(path: &Path) -> bool {
    fs::read_to_string(path).is_ok_and(|text| {
        text.lines()
            .map(|line| line.trim().trim_start_matches('/'))
            .any(|line| line == SETTINGS || line == ".claude/" || line == ".claude")
    })
}
