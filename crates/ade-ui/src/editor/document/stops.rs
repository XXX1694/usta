use std::ops::Range;

use ade_files::Spans;
use gpui_kit::component::input::{Rope, RopeExt as _};
use gpui_kit::{AnyWindowHandle, Context};

use super::Document;
use super::mistakes::carried;

#[derive(Default)]
pub(super) struct Stops {
    all: Vec<Vec<Range<usize>>>,
    at: usize,
    length: usize,
    has_typed: bool,
    window: Option<AnyWindowHandle>,
}

impl Stops {
    pub(super) fn in_a_window(window: AnyWindowHandle) -> Self {
        Self {
            window: Some(window),
            ..Self::default()
        }
    }

    pub(super) fn follow(&mut self, old: &Range<usize>, now: usize) {
        for place in self.all.iter_mut().flatten() {
            *place = carried(place, old, now);
        }
    }

    pub(super) fn learns(&mut self, text: &Rope, cursor: usize, cursors: usize) {
        let row = text.offset_to_point(cursor).row;
        let before = text.slice(text.line_start_offset(row)..cursor).to_string();
        let letter = before.chars().next_back().map_or(0, char::len_utf8);
        let grown = text.len().checked_sub(self.length);
        self.has_typed = letter > 0 && grown == Some(letter * cursors);
        self.length = text.len();
    }
}

impl Document {
    pub fn has_typed_a_letter(&self) -> bool {
        self.stops.has_typed
    }

    pub(in crate::editor) fn fills_in(
        &mut self,
        stops: Vec<Vec<Range<usize>>>,
        cursors: Vec<Range<usize>>,
        cx: &mut Context<Self>,
    ) {
        self.stops.has_typed = false;
        self.stops.at = 0;
        match stops.as_slice() {
            [] => self.chooses(cursors, cx),
            [only] => self.chooses(only.clone(), cx),
            [first, ..] => {
                self.chooses(first.clone(), cx);
                let document = cx.entity();
                cx.defer(move |cx| {
                    document.update(cx, |document, _| document.stops.all = stops);
                });
            }
        }
    }

    pub(in crate::editor) fn next_stop(&mut self, by: isize, cx: &mut Context<Self>) -> bool {
        let count = self.stops.all.len();
        let next = self.stops.at.checked_add_signed(by);
        let Some(next) = next.filter(|next| *next < count) else {
            return self.forgets_the_stops();
        };
        self.stops.at = next;
        let places = self.stops.all[next].clone();
        if next + 1 == count {
            self.stops.all.clear();
        }
        self.chooses(places, cx);
        true
    }

    pub(in crate::editor) fn forgets_the_stops(&mut self) -> bool {
        let had_some = !self.stops.all.is_empty();
        self.stops.all.clear();
        had_some
    }

    pub(in crate::editor) fn takes_above(
        &mut self,
        above: &str,
        also: &Spans,
        cx: &mut Context<Self>,
    ) {
        let (Some(field), Some(window)) = (self.field(), self.stops.window) else {
            return;
        };
        let text = field.read(cx).text();
        let is_untouched = text.len() >= above.len()
            && text.is_char_boundary(above.len())
            && text.slice(0..above.len()) == *above;
        if also.is_empty() || !is_untouched {
            return;
        }
        let also = Spans::new(also.iter().cloned().collect(), &text.to_string());
        let (Ok(also), document) = (also, cx.entity()) else {
            return;
        };
        cx.defer(move |cx| {
            window
                .update(cx, |_, window, cx| {
                    document.update(cx, |document, cx| document.replaces(&also, window, cx));
                })
                .ok();
        });
    }
}
