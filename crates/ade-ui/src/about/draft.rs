use std::collections::BTreeSet;

use ade_words as say;
use gpui_kit::Global;

pub(super) const KINDS: [Kind; 2] = [Kind::Problem, Kind::Idea];

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Kind {
    #[default]
    Problem,
    Idea,
}

impl Kind {
    pub(super) fn word(self) -> &'static str {
        match self {
            Kind::Problem => say::about::problem(),
            Kind::Idea => say::about::idea(),
        }
    }

    pub(super) fn asks(self) -> &'static str {
        match self {
            Kind::Problem => say::about::what_happened(),
            Kind::Idea => say::about::what_should_it_do(),
        }
    }
}

#[derive(Clone, Default)]
pub(super) struct Draft {
    pub(super) kind: Kind,
    pub(super) words: String,
    pub(super) gone: BTreeSet<&'static str>,
    pub(super) is_posted: bool,
}

impl Global for Draft {}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Went {
    Filled,
    Copied,
}

impl Went {
    pub(super) fn told(self) -> &'static str {
        match self {
            Self::Filled => say::about::filled_in(),
            Self::Copied => say::about::copied_paste_it(),
        }
    }
}
