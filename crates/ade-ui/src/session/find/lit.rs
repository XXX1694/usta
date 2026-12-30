use std::cell::Cell;
use std::ops::Range;
use std::rc::Rc;

use ade_core::EventId;
use ade_files::search::Search;
use gpui_kit::base::text::{RangeHighlight, RenderedText, TextViewState};
use gpui_kit::prelude::*;
use gpui_kit::{App, Context, Entity, HighlightStyle, Hsla};

use super::super::SessionView;
use super::Find;
use crate::detail::DetailLine;
use crate::fill;
use crate::tokens::space;

pub(in crate::session) type Marks = Vec<(Range<usize>, bool)>;

#[derive(Clone)]
pub(in crate::session) struct Marker {
    search: Rc<Search>,
    here: Option<usize>,
    seen: Rc<Cell<usize>>,
}

impl Marker {
    pub(in crate::session) fn marks(&self, text: &str) -> Marks {
        let places = self.search.places(text).into_iter();
        places
            .map(|place| {
                let nth = self.seen.get();
                self.seen.set(nth + 1);
                (place, self.here == Some(nth))
            })
            .collect()
    }

    pub(in crate::session) fn marks_lines(&self, lines: &mut [DetailLine]) -> bool {
        let mut has_it = false;
        for line in lines {
            if super::is_counted(&line.text) {
                line.found = self.marks(&line.text);
                has_it |= holds_it(&line.found);
            }
        }
        has_it
    }
}

pub(in crate::session) fn holds_it(marks: &Marks) -> bool {
    marks.iter().any(|(_, is_here)| *is_here)
}

pub(crate) fn ink(is_here: bool, cx: &App) -> Hsla {
    match is_here {
        true => fill::found_here(cx),
        false => fill::found(cx),
    }
}

pub(in crate::session) fn styled(
    marks: Marks,
    cx: &App,
) -> impl Iterator<Item = (Range<usize>, HighlightStyle)> {
    marks.into_iter().map(|(place, is_here)| {
        let style = HighlightStyle {
            background_color: Some(ink(is_here, cx)),
            ..HighlightStyle::default()
        };
        (place, style)
    })
}

pub(in crate::session) struct Lit {
    revision: u64,
    text: RenderedText,
}

impl Find {
    pub(in crate::session) fn marker(&self, key: EventId) -> Option<Marker> {
        let search = self.search.clone()?;
        let here = self.here().filter(|(passage, _)| passage.key == key);
        Some(Marker {
            search,
            here: here.map(|(_, nth)| nth),
            seen: Rc::default(),
        })
    }

    pub(in crate::session) fn lights_a_text(
        &self,
        key: EventId,
        state: &Entity<TextViewState>,
        lit: &mut Option<Lit>,
        cx: &mut Context<SessionView>,
    ) {
        let text = state.read(cx).rendered_text();
        let is_known = lit
            .as_ref()
            .is_some_and(|lit| lit.revision == self.revision && lit.text == text);
        if is_known {
            return;
        }
        let marks = self.marker(key).map(|marker| marker.marks(text.as_str()));
        let marks = marks.unwrap_or_default();
        let here = marks.iter().find(|(_, is_here)| *is_here);
        let here = here.map(|(place, _)| place.clone());
        let lights = marks.into_iter();
        let lights = lights.map(|(place, is_here)| RangeHighlight::new(place, ink(is_here, cx)));
        let lights: Vec<RangeHighlight> = lights.collect();
        state.update(cx, |state, cx| {
            state.set_range_highlights(lights, cx).ok();
            if let Some(here) = here {
                state.reveal_range(here, cx).ok();
            }
        });
        *lit = Some(Lit {
            revision: self.revision,
            text,
        });
    }
}

impl SessionView {
    pub(in crate::session) fn marker(&self, key: EventId) -> Option<Marker> {
        self.find.as_ref()?.marker(key)
    }

    pub(in crate::session) fn brings_the_line(&self) -> bool {
        let find = self.find.as_ref();
        find.is_some_and(|find| find.brings.replace(false))
    }

    pub(in crate::session) fn sees_the_place(&self) -> Option<impl IntoElement + use<>> {
        let find = self.find.as_ref()?;
        Some(find.sight.sight_in_list(&self.list, space::S6, space::S6))
    }
}
