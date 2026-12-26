use ade_core::Checkpoint;

use super::{Source, Told};
use crate::diff::FileDiff;
use crate::hunk::{DiffLine, Hunk, LineKind};

const AROUND: usize = 3;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Reason {
    Message(Checkpoint),
    Meanwhile(Checkpoint),
    Person(Option<Checkpoint>),
    Before,
    NotKnown,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Group {
    pub reason: Reason,
    pub files: Vec<FileDiff>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Place {
    Before,
    Message(usize),
    Meanwhile(usize),
    Person(Option<usize>),
    NotKnown,
}

fn place_of(source: Option<Source>) -> Place {
    match source {
        Some(Source::Edit { turn, .. }) => turn.map_or(Place::NotKnown, Place::Message),
        Some(Source::Meanwhile { turn, .. }) => turn.map_or(Place::NotKnown, Place::Meanwhile),
        Some(Source::Person { turn }) => Place::Person(turn),
        Some(Source::Before) => Place::Before,
        Some(Source::NotKnown) | None => Place::NotKnown,
    }
}

fn source_of(told: Option<&Told>, line: &DiffLine) -> Option<Source> {
    let story = &told?.story;
    match line.kind {
        LineKind::Removed => story.gone(line.old_line?),
        LineKind::Added => story.born(line.new_line?),
        LineKind::Context => None,
    }
}

fn number(place: Place) -> (usize, u8) {
    match place {
        Place::Before => (0, 0),
        Place::Message(turn) => (turn + 1, 0),
        Place::Meanwhile(turn) => (turn + 1, 1),
        Place::Person(turn) => (turn.map_or(0, |turn| turn + 1), 2),
        Place::NotKnown => (usize::MAX, 0),
    }
}

pub fn grouped(files: &[FileDiff], told: &[Option<Told>]) -> Vec<Group> {
    let mut found: Vec<(Place, Vec<FileDiff>)> = Vec::new();
    let messages = told.iter().flatten().map(|told| &told.messages).next();
    for (file, told) in files.iter().zip(told) {
        for (place, part) in parts(file, told.as_ref()) {
            match found.iter_mut().find(|(known, _)| *known == place) {
                Some((_, files)) => files.push(part),
                None => found.push((place, vec![part])),
            }
        }
    }
    found.sort_by_key(|(place, _)| number(*place));
    let named = |turn: usize| messages.and_then(|messages| messages.get(turn).cloned());
    let groups = found.into_iter().map(|(place, files)| Group {
        files,
        reason: match place {
            Place::Before => Reason::Before,
            Place::Message(turn) => named(turn).map_or(Reason::NotKnown, Reason::Message),
            Place::Meanwhile(turn) => named(turn).map_or(Reason::NotKnown, Reason::Meanwhile),
            Place::Person(turn) => Reason::Person(turn.and_then(named)),
            Place::NotKnown => Reason::NotKnown,
        },
    });
    groups.collect()
}

fn parts(file: &FileDiff, told: Option<&Told>) -> Vec<(Place, FileDiff)> {
    let places: Vec<Vec<Option<Place>>> = file
        .hunks
        .iter()
        .map(|hunk| {
            let lines = hunk.lines.iter();
            let place = |line: &DiffLine| {
                (line.kind != LineKind::Context).then(|| place_of(source_of(told, line)))
            };
            lines.map(place).collect()
        })
        .collect();
    let mut all: Vec<Place> = places.iter().flatten().flatten().copied().collect();
    all.sort_unstable();
    all.dedup();
    if all.is_empty() {
        return vec![(Place::NotKnown, file.clone())];
    }
    let of = |wanted: Place| {
        let hunks: Vec<Hunk> = file
            .hunks
            .iter()
            .zip(&places)
            .flat_map(|(hunk, places)| only(hunk, places, wanted))
            .collect();
        let count = |kind: LineKind| {
            let lines = hunks.iter().flat_map(|hunk| &hunk.lines);
            let count = lines.filter(|line| line.kind == kind).count();
            u32::try_from(count).unwrap_or(u32::MAX)
        };
        let part = FileDiff {
            added: count(LineKind::Added),
            removed: count(LineKind::Removed),
            hunks: Vec::new(),
            ..file.clone()
        };
        (wanted, FileDiff { hunks, ..part })
    };
    all.into_iter().map(of).collect()
}

fn only(hunk: &Hunk, places: &[Option<Place>], wanted: Place) -> Vec<Hunk> {
    let kept: Vec<DiffLine> = hunk
        .lines
        .iter()
        .zip(places)
        .filter_map(|(line, place)| match (place, line.kind) {
            (Some(place), _) if *place == wanted => Some(line.clone()),
            (_, LineKind::Removed) => None,
            _ => Some(DiffLine {
                kind: LineKind::Context,
                ..line.clone()
            }),
        })
        .collect();
    let changed: Vec<usize> = (0..kept.len())
        .filter(|at| kept[*at].kind != LineKind::Context)
        .collect();
    let mut ranges: Vec<(usize, usize)> = Vec::new();
    for at in changed {
        let (from, to) = (at.saturating_sub(AROUND), (at + AROUND + 1).min(kept.len()));
        match ranges.last_mut().filter(|(_, end)| *end >= from) {
            Some((_, end)) => *end = to,
            None => ranges.push((from, to)),
        }
    }
    let cut = ranges
        .into_iter()
        .map(|(from, to)| cut(hunk, &kept[from..to]));
    cut.collect()
}

fn cut(hunk: &Hunk, lines: &[DiffLine]) -> Hunk {
    let first = |of: fn(&DiffLine) -> Option<u32>| lines.iter().find_map(of);
    let count = |without: LineKind| {
        let lines = lines.iter().filter(|line| line.kind != without).count();
        u32::try_from(lines).unwrap_or(u32::MAX)
    };
    Hunk {
        old_start: first(|line| line.old_line).unwrap_or(hunk.old_start),
        old_len: count(LineKind::Added),
        new_start: first(|line| line.new_line).unwrap_or(hunk.new_start),
        new_len: count(LineKind::Removed),
        section: hunk.section.clone(),
        lines: lines.to_vec(),
    }
}
