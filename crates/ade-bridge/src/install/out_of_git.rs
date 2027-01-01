use std::fs;
use std::io;
use std::path::Path;

use ade_project::safe::leads_outside;

use super::SETTINGS;
use super::before::Excluded;
use super::plans::is_a_link;
use super::steps::{Does, Steps};
use super::trees::Trees;

pub(super) const UNMARKED: Excluded = Excluded {
    made: false,
    gap: false,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Line {
    Taken,
    NotThere,
    Kept,
}

pub(super) fn keeps_out(root: &Path, trees: &Trees, steps: &mut Steps) -> Option<Excluded> {
    let exclude = &trees.exclude;
    let has_a_place = exclude.parent().is_some_and(Path::is_dir);
    if !has_a_place || mentions(&root.join(".gitignore")) {
        return None;
    }
    if mentions(exclude) || is_not_ours_to_write(trees) {
        return None;
    }
    let found = match fs::read_to_string(exclude) {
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
    steps.puts(exclude.clone(), text, does);
    Some(Excluded {
        made: found.is_none(),
        gap,
    })
}

pub(super) fn lets_go(
    trees: &Trees,
    excluded: Option<Excluded>,
    a_tree_needs_it: bool,
    steps: &mut Steps,
) -> Line {
    let Some(excluded) = excluded else {
        return Line::NotThere;
    };
    if is_not_ours_to_write(trees) {
        return Line::Kept;
    }
    let found = match fs::read_to_string(&trees.exclude) {
        Ok(text) => text,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Line::NotThere,
        Err(_) => return Line::Kept,
    };
    let Some(without) = without_our_line(&found, excluded.gap) else {
        return Line::NotThere;
    };
    if a_tree_needs_it {
        return Line::Kept;
    }
    let left = Some(without).filter(|left| !(excluded.made && left.is_empty()));
    steps.lets_the_line_go(trees.exclude.clone(), left);
    Line::Taken
}

pub(super) fn could_go(trees: &Trees, a_tree_needs_it: bool) -> bool {
    !a_tree_needs_it && holds_the_line(trees) && !is_not_ours_to_write(trees)
}

pub(super) fn holds_the_line(trees: &Trees) -> bool {
    let found = fs::read_to_string(&trees.exclude).unwrap_or_default();
    found.lines().any(|line| line == SETTINGS)
}

fn is_not_ours_to_write(trees: &Trees) -> bool {
    is_a_link(&trees.exclude) || leads_outside(&trees.within, &trees.exclude)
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

fn mentions(path: &Path) -> bool {
    fs::read_to_string(path).is_ok_and(|text| {
        text.lines()
            .map(|line| line.trim().trim_start_matches('/'))
            .any(|line| line == SETTINGS || line == ".claude/" || line == ".claude")
    })
}
