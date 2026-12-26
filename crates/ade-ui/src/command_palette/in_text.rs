use std::mem;
use std::rc::Rc;

use ade_files::search::{Ask, InFile};
use ade_words as say;
use gpui_kit::{Context, Task};

use super::Palette;
use super::asked::Sign;
use super::finder::Finder;
use super::found::nothing_row;
use super::rows::Row;
use crate::editor::hunt::{Quest, Stop, stream};
use crate::editor::page::known;

const LEAST_LETTERS: usize = 2;
const MOST_LINES: usize = 200;
const SLOW_AFTER: usize = 4;

#[derive(Default)]
pub(super) struct InText {
    words: String,
    rows: Vec<Rc<Row>>,
    is_old: bool,
    is_asked: bool,
    is_cut: bool,
    looks: usize,
    stop: Stop,
    _asking: Option<Task<()>>,
}

pub(super) fn may_be_looked_for(words: &str) -> bool {
    words.chars().count() >= LEAST_LETTERS
}

impl InText {
    pub(super) fn lines(&self) -> &[Rc<Row>] {
        &self.rows
    }

    pub(super) fn is_done_with(&self, words: &str) -> bool {
        !may_be_looked_for(words) || (!self.is_asked && self.words == words)
    }

    pub(super) fn waits_for_other_words(&mut self) {
        *self = Self {
            rows: mem::take(&mut self.rows),
            is_old: true,
            ..Self::default()
        };
    }

    pub(super) fn is_behind(&self) -> bool {
        self.is_asked && (self.is_old || self.rows.is_empty())
    }

    pub(super) fn rows(&self) -> Vec<Rc<Row>> {
        let is_nothing = !self.words.is_empty() && !self.is_asked && self.rows.is_empty();
        match is_nothing {
            true => vec![Rc::new(nothing_row(&self.words))],
            false => self.rows.clone(),
        }
    }

    pub(super) fn note(&self) -> Option<String> {
        if self.is_asked && self.looks >= SLOW_AFTER {
            return Some(say::commands::searching().to_owned());
        }
        self.is_cut
            .then(|| say::commands::first_are_shown(MOST_LINES))
    }
}

impl Palette {
    pub(super) fn turns_to_the_text(&mut self, cx: &mut Context<Self>) {
        let is_new = |finder: &Finder| {
            let words = finder.asked.words.trim();
            finder.is_out_of_names && may_be_looked_for(words) && finder.in_text.words != words
        };
        if self.finder.as_ref().is_some_and(is_new) {
            self.seeks_in_the_text(cx);
        }
    }

    pub(super) fn seeks_in_the_text(&mut self, cx: &mut Context<Self>) {
        let Some(finder) = &mut self.finder else {
            return;
        };
        let words = match finder.asked.sign {
            Sign::Text => finder.asked.words.clone(),
            _ => finder.asked.words.trim().to_owned(),
        };
        if words == finder.in_text.words {
            return self.seek(cx);
        }
        let before = mem::take(&mut finder.in_text);
        if !may_be_looked_for(&words) {
            return self.seek(cx);
        }
        finder.in_text = InText {
            words: words.clone(),
            rows: before.rows,
            is_old: true,
            is_asked: true,
            ..InText::default()
        };
        let quest = Quest {
            root: finder.look.root.clone(),
            ask: Ask {
                words,
                ..Ask::default()
            },
            unsaved: known::unsaved_texts(cx),
        };
        let asking = stream(quest, &finder.in_text.stop, cx, Self::met_in_the_text);
        finder.in_text._asking = Some(asking);
        self.seek(cx);
    }

    fn met_in_the_text(&mut self, mut met: Vec<InFile>, is_over: bool, cx: &mut Context<Self>) {
        let Some(finder) = &mut self.finder else {
            return;
        };
        let (look, found) = (&finder.look, &mut finder.in_text);
        let was_slow = found.note().is_some();
        found.looks += 1;
        found.is_asked = !is_over;
        let is_news = is_over || !met.is_empty();
        if is_news && mem::take(&mut found.is_old) {
            found.rows.clear();
        }
        met.sort_by(|one, other| one.path.cmp(&other.path));
        for file in met {
            for hit in file.hits {
                if found.rows.len() == MOST_LINES {
                    found.is_cut = true;
                    found.stop.now();
                    break;
                }
                found.rows.push(Rc::new(look.line_row(&file.path, hit)));
            }
        }
        if is_news || was_slow != found.note().is_some() {
            self.seek(cx);
        }
        self.goes_if_it_was_told(cx);
    }
}
