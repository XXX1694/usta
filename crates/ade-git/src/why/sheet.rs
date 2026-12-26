use std::collections::{HashMap, HashSet};

use ade_core::broke::Hand;
use similar::{Algorithm, DiffOp};

use super::moved::what_moved;
use super::patch::{Patch, Sign};
use super::{Source, Step};

#[derive(Clone, Debug)]
pub(super) struct Line {
    pub(super) text: String,
    pub(super) source: Source,
    id: u32,
}

pub(super) struct Sheet {
    lines: Vec<Line>,
    taken: HashMap<u32, Source>,
    next: u32,
}

pub(super) fn is_telling(text: &str) -> bool {
    const LEAST: usize = 6;
    text.chars()
        .filter(|letter| letter.is_alphanumeric())
        .count()
        >= LEAST
}

fn compared(old: &[&str], new: &[&str]) -> Vec<DiffOp> {
    similar::capture_diff_slices(Algorithm::Patience, old, new)
}

impl Sheet {
    pub(super) fn of(text: &str) -> Self {
        let mut sheet = Self {
            lines: Vec::new(),
            taken: HashMap::new(),
            next: 0,
        };
        sheet.lines = text
            .lines()
            .map(|text| sheet.line(text, Source::Before))
            .collect();
        sheet
    }

    fn line(&mut self, text: &str, source: Source) -> Line {
        self.next += 1;
        Line {
            text: text.to_owned(),
            source,
            id: self.next,
        }
    }

    pub(super) fn sources(&self) -> Vec<Source> {
        self.lines.iter().map(|line| line.source).collect()
    }

    pub(super) fn took(&self, line: u32) -> Option<Source> {
        self.taken.get(&line).copied()
    }

    pub(super) fn shows(&self, text: &[&str]) -> Option<Vec<Option<u32>>> {
        let is_the_same = self
            .lines
            .iter()
            .map(|line| line.text.as_str())
            .eq(text.iter().copied());
        is_the_same.then(|| self.lines.iter().map(|line| Some(line.id)).collect())
    }

    pub(super) fn like(&self, text: &[&str]) -> Vec<Option<u32>> {
        let own: Vec<&str> = self.lines.iter().map(|line| line.text.as_str()).collect();
        let mut known = vec![None; text.len()];
        for op in compared(&own, text) {
            if let DiffOp::Equal {
                old_index,
                new_index,
                len,
            } = op
            {
                for at in 0..len {
                    known[new_index + at] = Some(self.lines[old_index + at].id);
                }
            }
        }
        known
    }

    pub(super) fn goes(&mut self, step: &Step) {
        let older: HashSet<u32> = self.lines.iter().map(|line| line.id).collect();
        let mut fallen: Vec<Vec<Line>> = Vec::new();
        let mut lost: Vec<&Patch> = Vec::new();
        let turn = step.turn;
        for edit in &step.edits {
            let source = Source::Edit {
                event: edit.event,
                turn,
            };
            if !self.takes(edit, source, &mut fallen) {
                lost.push(edit);
            }
        }
        let other = match step.hand {
            Hand::Person if step.edits.is_empty() => Source::Person { turn },
            Hand::Agent => Source::Meanwhile {
                turn,
                by_hand: step.by_hand,
            },
            Hand::NotKnown if step.by_hand => Source::Meanwhile {
                turn,
                by_hand: true,
            },
            Hand::Person | Hand::NotKnown => Source::NotKnown,
        };
        self.follows(step.text.as_deref().unwrap_or_default(), other, &mut fallen);
        self.finds_the_lost(&lost, turn, other);
        fallen
            .iter_mut()
            .for_each(|run| run.retain(|line| older.contains(&line.id)));
        let is_new = |line: &Line| !older.contains(&line.id);
        what_moved(&mut self.lines, is_new, &fallen);
    }

    fn place(&self, from: usize, old: &[&str]) -> Option<usize> {
        let stands = |at: usize| {
            let here = self.lines.get(at..at + old.len());
            here.is_some_and(|here| {
                here.iter()
                    .map(|line| line.text.as_str())
                    .eq(old.iter().copied())
            })
        };
        if stands(from) {
            return Some(from);
        }
        if !old.iter().any(|text| is_telling(text)) {
            return None;
        }
        let mut found = (0..self.lines.len()).filter(|at| stands(*at));
        let first = found.next()?;
        found.next().is_none().then_some(first)
    }

    fn takes(&mut self, edit: &Patch, source: Source, fallen: &mut Vec<Vec<Line>>) -> bool {
        let Some(hunks) = &edit.hunks else {
            return false;
        };
        let places: Option<Vec<usize>> = hunks
            .iter()
            .map(|hunk| self.place(hunk.from, &hunk.old()))
            .collect();
        let Some(places) = places.filter(|places| places.is_sorted()) else {
            return false;
        };
        for (hunk, place) in hunks.iter().zip(places).rev() {
            let old = hunk.old().len();
            let mut stood = self
                .lines
                .splice(place..place + old, [])
                .collect::<Vec<_>>()
                .into_iter();
            let mut run = Vec::new();
            let mut now = Vec::new();
            for (sign, text) in &hunk.lines {
                match sign {
                    Sign::Stays => now.extend(stood.next()),
                    Sign::Goes => run.extend(stood.next()),
                    Sign::Comes => now.push(self.line(text, source)),
                }
            }
            self.taken.extend(run.iter().map(|line| (line.id, source)));
            fallen.push(run);
            self.lines.splice(place..place, now);
        }
        true
    }

    fn follows(&mut self, text: &str, source: Source, fallen: &mut Vec<Vec<Line>>) {
        let new: Vec<&str> = text.lines().collect();
        let own: Vec<String> = self.lines.iter().map(|line| line.text.clone()).collect();
        let own: Vec<&str> = own.iter().map(String::as_str).collect();
        if own == new {
            return;
        }
        let mut stood: Vec<Option<Line>> = std::mem::take(&mut self.lines)
            .into_iter()
            .map(Some)
            .collect();
        let mut now = Vec::with_capacity(new.len());
        for op in compared(&own, &new) {
            if let DiffOp::Equal { old_index, len, .. } = op {
                now.extend(
                    stood[old_index..old_index + len]
                        .iter_mut()
                        .filter_map(Option::take),
                );
                continue;
            }
            let run: Vec<Line> = stood[op.old_range()]
                .iter_mut()
                .filter_map(Option::take)
                .collect();
            self.taken.extend(run.iter().map(|line| (line.id, source)));
            fallen.push(run);
            for text in &new[op.new_range()] {
                now.push(self.line(text, source));
            }
        }
        self.lines = now;
    }

    fn finds_the_lost(&mut self, lost: &[&Patch], turn: Option<usize>, other: Source) {
        if lost.is_empty() {
            return;
        }
        let mut told: HashMap<&str, Vec<Source>> = HashMap::new();
        for edit in lost {
            let source = Source::Edit {
                event: edit.event,
                turn,
            };
            for text in edit.added().filter(|text| is_telling(text)) {
                told.entry(text).or_default().push(source);
            }
        }
        let mut seen: HashMap<String, usize> = HashMap::new();
        for line in &self.lines {
            *seen.entry(line.text.clone()).or_default() += 1;
        }
        for line in self.lines.iter_mut().filter(|line| line.source == other) {
            if let Some([source]) = told.get(line.text.as_str()).map(Vec::as_slice)
                && seen.get(&line.text) == Some(&1)
            {
                line.source = *source;
            }
        }
    }
}
