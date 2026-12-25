use std::collections::HashMap;
use std::ops::Range;
use std::sync::Arc;

use similar::{MergeRegion, MergeResolution, TextMerge};

use crate::spans::{Span, Spans, starts_of};

const MOST_BYTES: usize = 2 * 1024 * 1024;

#[derive(Clone, Debug)]
pub enum Meeting {
    Same,
    Theirs(Spans),
    Both(Spans),
    Clash(Clash),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Choice {
    Ours,
    Theirs,
    Both,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Piece {
    Agreed(String),
    Parted {
        base: String,
        ours: String,
        theirs: String,
    },
}

#[derive(Clone, Debug)]
pub struct Clash {
    base: Arc<str>,
    ours: Arc<str>,
    theirs: Arc<str>,
    parts: Vec<Part>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Place {
    pub base: Range<usize>,
    pub ours: Range<usize>,
    pub theirs: Range<usize>,
}

#[derive(Clone, Debug)]
struct Part {
    place: Place,
    from: Side,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Side {
    Ours,
    OnlyOurs,
    Theirs,
    Nobody,
}

#[derive(Clone, Debug)]
pub struct Settled {
    pub base: String,
    pub edits: Spans,
}

pub fn meet(base: &str, ours: &str, theirs: &str) -> Meeting {
    if theirs == ours || theirs == base {
        return Meeting::Same;
    }
    if ours == base {
        return Meeting::Theirs(Spans::between(ours, theirs));
    }
    let clash = Clash {
        parts: parts(base, ours, theirs),
        base: base.into(),
        ours: ours.into(),
        theirs: theirs.into(),
    };
    if clash.places().next().is_some() {
        return Meeting::Clash(clash);
    }
    let brought: Vec<Span> = clash
        .parts
        .iter()
        .filter(|part| part.from == Side::Theirs)
        .map(|part| Span {
            old: part.place.ours.clone(),
            new: theirs[part.place.theirs.clone()].to_owned(),
        })
        .collect();
    match Spans::new(brought, ours) {
        Ok(spans) if spans.is_empty() => Meeting::Same,
        Ok(spans) => Meeting::Both(spans),
        Err(_) => Meeting::Clash(Clash {
            parts: vec![everything(base, ours, theirs)],
            ..clash
        }),
    }
}

pub(crate) fn given_back(earlier: &str, saved: &str, now: &str) -> Vec<Place> {
    let mut places = undone(earlier, saved, now);
    let is_what_it_was = |(place, from): &(Place, Side)| {
        let is_whole = now == earlier && place.theirs == (0..now.len());
        *from == Side::OnlyOurs || is_whole
    };
    if !places.iter().any(is_what_it_was) {
        places.clear();
    }
    places.into_iter().map(|(place, _)| place).collect()
}

pub(crate) fn gone(earlier: &str, saved: &str, now: &str) -> Vec<Place> {
    let is_gone = |(place, _): &(Place, Side)| {
        let before = Counted::of(&earlier[place.base.clone()]);
        let mine = Counted::of(&saved[place.ours.clone()]);
        let there = Counted::of(&now[place.theirs.clone()]);
        mine.0
            .iter()
            .any(|(line, times)| *times > before.times(line) && there.times(line) < *times)
            || before.0.iter().any(|(line, times)| {
                *times > mine.times(line) && there.times(line) > mine.times(line)
            })
    };
    let mut places = undone(earlier, saved, now);
    places.retain(is_gone);
    places.into_iter().map(|(place, _)| place).collect()
}

fn undone(earlier: &str, saved: &str, now: &str) -> Vec<(Place, Side)> {
    let differs = |place: &Place| {
        !is_the_same_but_for_spaces(&saved[place.ours.clone()], &now[place.theirs.clone()])
    };
    parts(earlier, saved, now)
        .into_iter()
        .filter(|part| matches!(part.from, Side::OnlyOurs | Side::Nobody))
        .filter(|part| differs(&part.place))
        .map(|part| (part.place, part.from))
        .collect()
}

fn is_the_same_but_for_spaces(one: &str, other: &str) -> bool {
    let letters = |text: &str| -> String {
        let letters = text.chars().filter(|letter| !letter.is_whitespace());
        letters.collect()
    };
    letters(one) == letters(other)
}

struct Counted<'a>(HashMap<&'a str, usize>);

impl<'a> Counted<'a> {
    fn of(text: &'a str) -> Self {
        let mut lines = HashMap::new();
        for line in text.lines().map(str::trim).filter(|line| !line.is_empty()) {
            *lines.entry(line).or_default() += 1;
        }
        Self(lines)
    }

    fn times(&self, line: &str) -> usize {
        self.0.get(line).copied().unwrap_or(0)
    }
}

fn parts(base: &str, ours: &str, theirs: &str) -> Vec<Part> {
    if [base, ours, theirs]
        .iter()
        .any(|text| text.len() > MOST_BYTES)
    {
        return vec![everything(base, ours, theirs)];
    }
    let merge = TextMerge::from_lines(base, ours, theirs);
    let base = Lines::of(|at| merge.base_line(at));
    let ours = Lines::of(|at| merge.ours_line(at));
    let theirs = Lines::of(|at| merge.theirs_line(at));
    merge
        .regions()
        .iter()
        .map(|region: &MergeRegion| Part {
            place: Place {
                base: base.bytes(region.base_range()),
                ours: ours.bytes(region.ours_range()),
                theirs: theirs.bytes(region.theirs_range()),
            },
            from: match region.resolution() {
                MergeResolution::Unchanged | MergeResolution::Both => Side::Ours,
                MergeResolution::Ours => Side::OnlyOurs,
                MergeResolution::Theirs => Side::Theirs,
                _ => Side::Nobody,
            },
        })
        .collect()
}

fn everything(base: &str, ours: &str, theirs: &str) -> Part {
    Part {
        place: Place {
            base: 0..base.len(),
            ours: 0..ours.len(),
            theirs: 0..theirs.len(),
        },
        from: Side::Nobody,
    }
}

struct Lines(Vec<usize>);

impl Lines {
    fn of<'a>(line: impl Fn(usize) -> Option<&'a str>) -> Self {
        let lines: Vec<&str> = (0..).map_while(line).collect();
        Self(starts_of(&lines))
    }

    fn bytes(&self, lines: Range<usize>) -> Range<usize> {
        self.0[lines.start]..self.0[lines.end]
    }
}

impl Clash {
    pub fn places(&self) -> impl Iterator<Item = &Place> {
        let parted = self.parts.iter().filter(|part| part.from == Side::Nobody);
        parted.map(|part| &part.place)
    }

    pub fn ours(&self) -> &str {
        &self.ours
    }

    pub fn theirs(&self) -> &str {
        &self.theirs
    }

    pub fn pieces(&self) -> Vec<Piece> {
        let mut pieces: Vec<Piece> = Vec::new();
        for Part { place, from } in &self.parts {
            let ours = &self.ours[place.ours.clone()];
            let theirs = &self.theirs[place.theirs.clone()];
            let agreed = match from {
                Side::Ours | Side::OnlyOurs => ours,
                Side::Theirs => theirs,
                Side::Nobody => {
                    pieces.push(Piece::Parted {
                        base: self.base[place.base.clone()].to_owned(),
                        ours: ours.to_owned(),
                        theirs: theirs.to_owned(),
                    });
                    continue;
                }
            };
            match pieces.last_mut() {
                Some(Piece::Agreed(before)) => before.push_str(agreed),
                _ => pieces.push(Piece::Agreed(agreed.to_owned())),
            }
        }
        pieces
    }

    pub fn resolved(&self, choices: &[Choice]) -> Option<String> {
        if choices.len() != self.places().count() {
            return None;
        }
        let mut choices = choices.iter();
        let mut written = String::with_capacity(self.ours.len() + self.theirs.len());
        for piece in self.pieces() {
            match piece {
                Piece::Agreed(text) => written.push_str(&text),
                Piece::Parted { ours, theirs, .. } => {
                    written.push_str(&chosen(*choices.next()?, &ours, &theirs));
                }
            }
        }
        Some(written)
    }

    pub fn settle(&self, at: usize, choice: Choice) -> Option<Settled> {
        let place = self.places().nth(at)?;
        let theirs = &self.theirs[place.theirs.clone()];
        let new = chosen(choice, &self.ours[place.ours.clone()], theirs);
        let old = place.ours.clone();
        let mut base = self.base.to_string();
        base.replace_range(place.base.clone(), theirs);
        Some(Settled {
            base,
            edits: Spans::new(vec![Span { old, new }], &self.ours).ok()?,
        })
    }
}

fn chosen(choice: Choice, ours: &str, theirs: &str) -> String {
    match choice {
        Choice::Ours => ours.to_owned(),
        Choice::Theirs => theirs.to_owned(),
        Choice::Both if ours.is_empty() || ours.ends_with('\n') => format!("{ours}{theirs}"),
        Choice::Both => format!("{ours}\n{theirs}"),
    }
}
