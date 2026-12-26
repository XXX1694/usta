use std::ops::Range;

use regex::Regex;

use crate::ask::Ask;
use crate::change::{Change, Recording};
use crate::commands::Prompt;
use crate::insert::Inserting;
use crate::key::Key;
use crate::motion::{Column, Sought};
use crate::normal::Pending;
use crate::registers::{Registers, is_of_the_system};
use crate::sheet::Sheet;
use crate::text::Text;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Mode {
    #[default]
    Normal,
    Insert,
    Visual,
    VisualLines,
}

#[derive(Clone, Copy, Debug)]
pub struct View<'a> {
    pub text: &'a str,
    pub cursor: usize,
    pub half_a_page: usize,
    pub indent: &'a str,
    pub clipboard: Option<&'a str>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Did {
    pub is_taken: bool,
    pub edit: Option<(Range<usize>, String)>,
    pub cursor: usize,
    pub selection: Option<Range<usize>>,
    pub asks: Vec<Ask>,
}

pub(crate) struct Hand<'a> {
    pub(crate) sheet: Sheet<'a>,
    pub(crate) at: usize,
    pub(crate) view: View<'a>,
    pub(crate) asks: Vec<Ask>,
}

#[derive(Clone, Debug, Default)]
pub struct Vim {
    pub(crate) mode: Mode,
    pub(crate) pending: Pending,
    pub(crate) registers: Registers,
    pub(crate) column: Option<Column>,
    pub(crate) anchor: usize,
    pub(crate) head: usize,
    is_chosen_outside: bool,
    pub(crate) sought: Option<Sought>,
    pub(crate) pattern: Option<(Regex, bool)>,
    pub(crate) prompt: Option<Prompt>,
    pub(crate) inserting: Option<Inserting>,
    pub(crate) last: Option<Change>,
    pub(crate) recording: Recording,
    pub(crate) last_lines: Option<Range<usize>>,
}

impl Vim {
    pub fn mode(&self) -> Mode {
        self.mode
    }

    pub fn typed(&self) -> String {
        match &self.prompt {
            Some(prompt) => prompt.shown(),
            None => self.pending.shown(),
        }
    }

    pub fn head(&self) -> usize {
        self.head
    }

    pub fn is_at_rest(&self) -> bool {
        self.mode == Mode::Normal && self.typed().is_empty()
    }

    pub fn wants_a_letter(&self) -> bool {
        self.mode == Mode::Insert || self.prompt.is_some() || self.pending.wants_a_letter()
    }

    pub fn wants_the_clipboard(&self) -> bool {
        self.pending.register.is_some_and(is_of_the_system)
    }

    pub fn found(&self) -> Option<&Regex> {
        self.pattern.as_ref().map(|(pattern, _)| pattern)
    }

    pub fn is_carried(&mut self, carry: impl Fn(usize) -> usize) {
        if let Some(inserting) = &mut self.inserting {
            inserting.is_carried(carry);
        }
    }

    pub fn is_moved(&mut self, selection: Range<usize>, cursor: usize) {
        self.pending = Pending::default();
        self.recording.forgets();
        self.column = None;
        if self.mode == Mode::Insert {
            if let Some(inserting) = &mut self.inserting {
                inserting.is_moved(cursor);
            }
            return;
        }
        if selection.is_empty() {
            self.mode = Mode::Normal;
            return;
        }
        self.mode = Mode::Visual;
        self.anchor = match cursor == selection.start {
            true => selection.end,
            false => selection.start,
        };
        self.head = cursor;
        self.is_chosen_outside = true;
    }

    fn stands_on_the_last_letter(&mut self, text: Text<'_>) {
        if !std::mem::take(&mut self.is_chosen_outside) || !self.is_visual() {
            return;
        }
        let end = match self.anchor < self.head {
            true => &mut self.head,
            false => &mut self.anchor,
        };
        *end = text.before(*end).map_or(0, |(at, _)| at);
    }

    pub fn takes(&mut self, key: Key, view: &View<'_>) -> Did {
        self.stands_on_the_last_letter(Text(view.text));
        let mut hand = Hand {
            sheet: Sheet::over(view.text),
            at: match self.mode {
                Mode::Visual | Mode::VisualLines => self.head.min(view.text.len()),
                Mode::Insert => view.cursor.min(view.text.len()),
                Mode::Normal => Text(view.text).stays(view.cursor),
            },
            view: *view,
            asks: Vec::new(),
        };
        let is_taken = match (&self.prompt, self.mode) {
            (Some(_), _) => self.prompts(key, &mut hand),
            (None, Mode::Insert) => self.inserts(key, &mut hand),
            (None, _) => {
                self.recording.hears(key);
                self.obeys(key, &mut hand);
                true
            }
        };
        self.answers(is_taken, hand)
    }

    fn answers(&mut self, is_taken: bool, hand: Hand<'_>) -> Did {
        let text = hand.sheet.text();
        let cursor = match self.mode {
            Mode::Normal => text.stays(hand.at),
            _ => hand.at.min(text.len()),
        };
        self.head = cursor;
        Did {
            is_taken,
            selection: self.selected(text, cursor),
            edit: hand.sheet.edit(),
            asks: hand.asks,
            cursor,
        }
    }
}
