use std::ops::Range;
use std::time::Duration;

use similar::{DiffOp, TextDiff};

const LONGEST_COMPARISON: Duration = Duration::from_millis(500);

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Span {
    pub old: Range<usize>,
    pub new: String,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Spans {
    spans: Vec<Span>,
    length: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
pub enum Misplaced {
    #[error("two edits change the same place")]
    Overlap,
    #[error("an edit lies outside the text or cuts a letter in two")]
    Outside,
}

impl Spans {
    pub fn new(mut spans: Vec<Span>, text: &str) -> Result<Self, Misplaced> {
        spans.sort_by_key(|span| (span.old.start, span.old.end));
        if spans
            .iter()
            .any(|span| text.get(span.old.clone()).is_none())
        {
            return Err(Misplaced::Outside);
        }
        let overlap = |pair: &[Span]| pair[0].old.end > pair[1].old.start;
        if spans.windows(2).any(overlap) {
            return Err(Misplaced::Overlap);
        }
        Ok(Self {
            spans,
            length: text.len(),
        })
    }

    pub fn between(old: &str, new: &str) -> Self {
        let lines = |text| -> Vec<&str> { str::split_inclusive(text, '\n').collect() };
        let (before, after) = (lines(old), lines(new));
        let compared = TextDiff::configure()
            .timeout(LONGEST_COMPARISON)
            .diff_slices(&before, &after);
        let (from, to) = (starts_of(&before), starts_of(&after));
        let mut spans: Vec<(Range<usize>, Range<usize>)> = Vec::new();
        for op in compared.ops() {
            if matches!(op, DiffOp::Equal { .. }) {
                continue;
            }
            let (lines, others) = (op.old_range(), op.new_range());
            let taken = from[lines.start]..from[lines.end];
            let given = to[others.start]..to[others.end];
            match spans.last_mut() {
                Some((before, after)) if before.end == taken.start && after.end == given.start => {
                    before.end = taken.end;
                    after.end = given.end;
                }
                _ => spans.push((taken, given)),
            }
        }
        let spans = spans
            .into_iter()
            .map(|(taken, given)| narrowed(old, taken, &new[given]))
            .collect();
        Self {
            spans,
            length: old.len(),
        }
    }

    pub fn is_empty(&self) -> bool {
        self.spans.is_empty()
    }

    pub fn iter(&self) -> impl ExactSizeIterator<Item = &Span> {
        self.spans.iter()
    }

    pub fn apply(&self, text: &str) -> Option<String> {
        if text.len() != self.length {
            return None;
        }
        let mut written = String::with_capacity(text.len());
        let mut at = 0;
        for span in &self.spans {
            written.push_str(text.get(at..span.old.start)?);
            written.push_str(&span.new);
            at = span.old.end;
        }
        written.push_str(text.get(at..)?);
        Some(written)
    }

    pub fn whole(&self, text: &str) -> Option<Span> {
        let (first, last) = (self.spans.first()?, self.spans.last()?);
        let old = first.old.start..last.old.end;
        let after = text.len().checked_sub(old.end)?;
        let written = self.apply(text)?;
        let new = written.get(old.start..written.len() - after)?.to_owned();
        Some(Span { old, new })
    }

    pub fn back(&self, was: impl Fn(Range<usize>) -> String) -> Self {
        let mut moved = 0_isize;
        let spans = self.spans.iter().map(|span| {
            let start = span.old.start.saturating_add_signed(moved);
            moved += span.new.len().cast_signed() - span.old.len().cast_signed();
            Span {
                old: start..start + span.new.len(),
                new: was(span.old.clone()),
            }
        });
        let spans = spans.collect();
        Self {
            spans,
            length: self.length.saturating_add_signed(moved),
        }
    }

    pub fn carry(&self, place: usize) -> usize {
        self.carried(place, pushes)
    }

    pub fn carry_range(&self, place: &Range<usize>) -> Range<usize> {
        if place.is_empty() {
            let at = self.carry(place.start);
            return at..at;
        }
        let start = self.carried(place.start, |span| span.old.is_empty());
        let end = self.carried(place.end, |_| false);
        start..end.max(start)
    }

    fn carried(&self, place: usize, pushes: impl Fn(&Span) -> bool) -> usize {
        let mut now = place;
        for span in &self.spans {
            let Range { start, end } = span.old;
            if start > place || (start == place && !pushes(span)) {
                break;
            }
            if end > place {
                let inside = span.new.floor_char_boundary(place - start);
                return now - (place - start) + inside;
            }
            now = now - (end - start) + span.new.len();
        }
        now
    }
}

fn pushes(span: &Span) -> bool {
    span.old.is_empty() && span.new.ends_with('\n')
}

pub(crate) fn starts_of(lines: &[&str]) -> Vec<usize> {
    let mut at = 0;
    let ends = lines.iter().map(|line| {
        at += line.len();
        at
    });
    std::iter::once(0).chain(ends).collect()
}

fn narrowed(old: &str, taken: Range<usize>, given: &str) -> Span {
    let before = &old[taken.clone()];
    let same = |pair: &(char, char)| pair.0 == pair.1;
    let length = |pairs: usize, text: &str, from_the_end: bool| -> usize {
        let letters = text.chars();
        match from_the_end {
            true => letters.rev().take(pairs).map(char::len_utf8).sum(),
            false => letters.take(pairs).map(char::len_utf8).sum(),
        }
    };
    let ahead = before.chars().zip(given.chars()).take_while(same).count();
    let ahead = length(ahead, given, false);
    let (rest, rest_given) = (&before[ahead..], &given[ahead..]);
    let behind = rest.chars().rev().zip(rest_given.chars().rev());
    let behind = length(behind.take_while(same).count(), rest_given, true);
    Span {
        old: taken.start + ahead..taken.end - behind,
        new: rest_given[..rest_given.len() - behind].to_owned(),
    }
}
