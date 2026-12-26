mod grouped;
mod moved;
mod patch;
mod sheet;
mod told;

use ade_core::EventId;
use ade_core::broke::Hand;

pub use grouped::{Group, Reason, grouped};
pub use patch::Patch;
use sheet::Sheet;
pub use told::{Edited, Told, is_the_file, told};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Source {
    Before,
    Edit { event: EventId, turn: Option<usize> },
    Meanwhile { turn: Option<usize>, by_hand: bool },
    Person { turn: Option<usize> },
    NotKnown,
}

#[derive(Clone, Debug)]
pub struct Step {
    pub turn: Option<usize>,
    pub hand: Hand,
    pub by_hand: bool,
    pub edits: Vec<Patch>,
    pub text: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Story {
    born: Vec<Source>,
    gone: Vec<Option<Source>>,
}

impl Source {
    #[must_use]
    pub fn among_others(self) -> Self {
        match self {
            Source::Person { .. } => Source::NotKnown,
            known => known,
        }
    }

    pub fn turn(self) -> Option<usize> {
        match self {
            Source::Edit { turn, .. }
            | Source::Meanwhile { turn, .. }
            | Source::Person { turn } => turn,
            Source::Before | Source::NotKnown => None,
        }
    }
}

impl Story {
    pub fn of(committed: Option<&str>, first: Option<&str>, steps: &[Step]) -> Self {
        let mut sheet = Sheet::of(first.unwrap_or_default());
        let committed: Vec<&str> = committed.unwrap_or_default().lines().collect();
        let mut known = sheet.shows(&committed);
        for step in steps {
            sheet.goes(step);
            known = sheet.shows(&committed).or(known);
        }
        let known = known.unwrap_or_else(|| Sheet::of(first.unwrap_or_default()).like(&committed));
        let gone = known.into_iter().map(|line| sheet.took(line?)).collect();
        Self {
            born: sheet.sources(),
            gone,
        }
    }

    fn among_others(self) -> Self {
        let gone = self.gone.into_iter();
        Self {
            born: self.born.into_iter().map(Source::among_others).collect(),
            gone: gone
                .map(|source| source.map(Source::among_others))
                .collect(),
        }
    }

    pub fn born(&self, line: u32) -> Option<Source> {
        let at = usize::try_from(line).ok()?.checked_sub(1)?;
        self.born.get(at).copied()
    }

    pub fn gone(&self, line: u32) -> Option<Source> {
        let at = usize::try_from(line).ok()?.checked_sub(1)?;
        self.gone.get(at).copied().flatten()
    }
}
