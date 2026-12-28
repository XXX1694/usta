use std::mem;

use gpui_kit::component::input::{EditorState, RopeExt as _};
use gpui_kit::{Context, Pixels, Window, px};

use super::Document;
use super::bringing::{A_THIRD, shows, shows_below, shows_site};
use super::folds::opens_around;
use crate::cockpit::Where;
use crate::editor::spot::Spot;

const MOST_SOUGHT: usize = 2 * 1024 * 1024;
const NOBODY_SCROLLED: f64 = 0.5;

#[derive(Debug, Default)]
pub(super) struct Going {
    to: Option<Spot>,
    pub(super) shows: Option<usize>,
    edited: Option<Where>,
    shown: Option<Shown>,
    parts_above: usize,
}

#[derive(Clone, Copy, Debug)]
struct Shown {
    place: usize,
    cursor: usize,
    turn: u64,
    room: Pixels,
    drawn: Option<Drawn>,
}

#[derive(Clone, Copy, Debug)]
struct Drawn {
    scrolled: f64,
    room: Pixels,
}

impl Drawn {
    fn of(field: &EditorState) -> Self {
        Self {
            scrolled: field.scroll_y_f64(),
            room: field.input_bounds().size.height,
        }
    }

    fn is_scrolled_by_a_hand(&self, before: &Self) -> bool {
        let moved = (self.scrolled - before.scrolled).abs() >= NOBODY_SCROLLED;
        moved && self.room == before.room
    }
}

impl Shown {
    fn of(place: usize, turn: u64, field: &EditorState) -> Self {
        Self {
            place,
            cursor: field.cursor(),
            turn,
            room: field.input_bounds().size.height,
            drawn: None,
        }
    }

    fn is_left_alone(&mut self, turn: u64, field: &EditorState) -> bool {
        let now = Drawn::of(field);
        let before = self.drawn.replace(now).unwrap_or(now);
        let is_as_it_was = field.cursor() == self.cursor && turn == self.turn;
        is_as_it_was && !now.is_scrolled_by_a_hand(&before)
    }
}

impl Document {
    pub fn goes_to_a_spot(&mut self, spot: Spot, cx: &mut Context<Self>) {
        let Some(field) = self.field().cloned() else {
            self.going.to = Some(spot);
            return;
        };
        let place = spot.place_in(field.read(cx).text());
        field.update(cx, |field, cx| {
            opens_around(field, place.start, cx);
            field.set_selected_range(place.clone(), cx);
        });
        self.going.shows = Some(place.start);
        cx.notify();
    }

    pub(in crate::editor) fn shows_where_it_is_edited(
        &mut self,
        place: Where,
        cx: &mut Context<Self>,
    ) {
        let Some(field) = self.field().cloned() else {
            self.going.edited = Some(place);
            return;
        };
        let text = field.read(cx).text();
        let row = match place {
            Where::Line(line) => Some(line.saturating_sub(1).min(text.lines_len() - 1)),
            Where::Words(_) if text.len() > MOST_SOUGHT => None,
            Where::Words(words) => {
                let found = text.to_string().find(&words);
                found.map(|found| text.offset_to_point(found).row)
            }
            Where::Somewhere => None,
        };
        let Some(row) = row else {
            return;
        };
        let line = text.line_start_offset(row)..text.line_end_offset(row);
        self.going.shows = Some(line.start);
        self.lights(std::iter::once(line).collect(), cx);
        cx.notify();
    }

    pub(super) fn goes_on(&mut self, cx: &mut Context<Self>) {
        if let Some(place) = self.going.edited.take() {
            self.shows_where_it_is_edited(place, cx);
        }
        if let Some(spot) = self.going.to.take() {
            self.goes_to_a_spot(spot, cx);
        }
    }

    fn place_to_show_again(&mut self, field: &EditorState) -> Option<usize> {
        let turn = self.turn;
        let shown = self.going.shown.as_mut()?;
        if !shown.is_left_alone(turn, field) {
            self.going.shown = None;
            return None;
        }
        let has_another_room = field.input_bounds().size.height != shown.room;
        has_another_room.then_some(shown.place)
    }

    fn looks_again_after_the_frame(&self, window: &mut Window, cx: &mut Context<Self>) {
        cx.on_next_frame(window, |document, _, cx| {
            let field = document.field().cloned();
            let again = field.and_then(|field| document.place_to_show_again(field.read(cx)));
            if again.is_some() {
                cx.notify();
            }
        });
    }

    pub(in crate::editor) fn is_moved_by_a_hand(&mut self) {
        self.going.shown = None;
    }

    pub(in crate::editor) fn stands_under(
        &mut self,
        parts: usize,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let is_new = mem::replace(&mut self.going.parts_above, parts) != parts;
        if is_new && self.going.shown.is_some() {
            self.looks_again_after_the_frame(window, cx);
        }
    }

    pub fn shows_where_it_goes(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(field) = self.field().cloned() else {
            return;
        };
        let again = self.place_to_show_again(field.read(cx));
        let Some(place) = self.going.shows.or(again) else {
            return;
        };
        let is_ready = {
            let read = field.read(cx);
            read.line_height().is_some() && read.input_bounds().size.height > px(0.)
        };
        if !is_ready {
            return cx.on_next_frame(window, |_, _, cx| cx.notify());
        }
        self.going.shows = None;
        let matching = self.sites().and_then(|(_, sites)| {
            sites
                .iter()
                .find(|site| site.place.start == place || site.holds(place))
                .map(|site| site.place.clone())
        });
        if let Some(site_place) = matching {
            let (anchor, rows) = self.site_span(field.read(cx), &site_place);
            shows_site(&field, anchor, rows, A_THIRD, cx);
        } else if self.is_of_a_merge() {
            shows_below(&field, place, A_THIRD, cx);
        } else {
            shows(&field, place, cx);
        }
        self.going.shown = Some(Shown::of(place, self.turn, field.read(cx)));
        self.looks_again_after_the_frame(window, cx);
    }
}
