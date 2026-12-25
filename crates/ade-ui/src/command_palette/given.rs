use std::path::PathBuf;
use std::rc::Rc;

use ade_files::search::Hit;
use gpui_kit::{App, Entity, SharedString, Window};

use super::arranged::section;
use super::found::nothing_row;
use super::open_with;
use super::rank::Sought;
use super::rows::{Kind, Row, Section};
use super::{Finder, Palette};
use crate::cockpit::Cockpit;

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

pub(crate) fn open_places(
    cockpit: &Entity<Cockpit>,
    places: Places,
    window: &mut Window,
    cx: &mut App,
) {
    let palette = open_with(cockpit, String::new(), window, cx);
    if let Some(palette) = palette {
        palette.update(cx, |palette: &mut Palette, cx| {
            if let Some(finder) = &mut palette.finder {
                finder.is_given(places);
            }
            palette.seek(cx);
        });
    }
}
