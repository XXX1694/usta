use std::path::{Path, PathBuf};
use std::rc::Rc;

use ade_files::search::Hit;
use ade_words::{self as say, figures};
use chrono::Datelike as _;
use gpui_kit::{App, Entity, SharedString, Window};

use super::arranged::section;
use super::face::Face;
use super::found::nothing_row;
use super::grown::open_with;
use super::rank::Sought;
use super::rows::{AtRest, Kind, Row, Section, Target};
use super::{Finder, Palette};
use crate::cockpit::Cockpit;
use crate::editor::disk::past::Past;

pub(crate) struct Places {
    pub(crate) title: SharedString,
    pub(crate) lines: Vec<(PathBuf, Hit)>,
}

#[derive(Default)]
pub(super) struct Given {
    title: SharedString,
    rows: Vec<Rc<Row>>,
}

impl Given {
    pub(super) fn is_there(&self) -> bool {
        !self.rows.is_empty()
    }

    pub(super) fn section(&self, sought: &Sought, words: &str) -> Section {
        let met = |sought: &Sought| -> Vec<Rc<Row>> {
            let met = self.rows.iter().filter(|row| row.hit(sought).is_some());
            met.cloned().collect()
        };
        let mut rows = met(sought);
        if rows.is_empty() {
            rows = met(&sought.on_the_other_keyboard());
        }
        if rows.is_empty() {
            rows.push(Rc::new(nothing_row(words)));
        }
        Section {
            told: Some(self.title.clone()),
            ..section(Kind::Best, rows)
        }
    }
}

impl Finder {
    fn is_given(&mut self, places: Places) {
        let rows = places.lines.into_iter().map(|(path, hit)| {
            let shown = path.strip_prefix(&self.look.root).unwrap_or(&path);
            Rc::new(self.look.line_row(&shown.to_string_lossy(), hit))
        });
        self.given = Given {
            title: places.title,
            rows: rows.collect(),
        };
    }
}

fn past_row(path: &Path, past: Past) -> Row {
    let day = figures::day(past.at.month0() as usize, past.at.day());
    Row {
        label: format!("{day}, {}", past.at.format("%H:%M")).into(),
        keywords: Vec::new(),
        target: Target::Past(path.to_owned(), past.text),
        face: Face::Message {
            said: say::code::differs_in_lines(past.lines).into(),
        },
        other_names: Vec::new(),
        at_rest: AtRest::Always,
    }
}

pub(crate) fn open_past(
    cockpit: &Entity<Cockpit>,
    path: &Path,
    past: Vec<Past>,
    window: &mut Window,
    cx: &mut App,
) {
    let rows = past.into_iter().map(|past| Rc::new(past_row(path, past)));
    let given = Given {
        title: say::code::past_versions().into(),
        rows: rows.collect(),
    };
    opens_with(cockpit, |finder| finder.given = given, window, cx);
}

pub(crate) fn open_places(
    cockpit: &Entity<Cockpit>,
    places: Places,
    window: &mut Window,
    cx: &mut App,
) {
    opens_with(cockpit, |finder| finder.is_given(places), window, cx);
}

fn opens_with(
    cockpit: &Entity<Cockpit>,
    gives: impl FnOnce(&mut Finder),
    window: &mut Window,
    cx: &mut App,
) {
    let palette = open_with(cockpit, String::new(), window, cx);
    if let Some(palette) = palette {
        palette.update(cx, |palette: &mut Palette, cx| {
            if let Some(finder) = &mut palette.finder {
                gives(finder);
            }
            palette.seek(cx);
        });
    }
}
