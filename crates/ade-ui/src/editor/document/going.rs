use gpui_kit::component::input::RopeExt as _;
use gpui_kit::{Context, Window, px};

use super::Document;
use super::bringing::{A_THIRD, shows, shows_below, shows_site};
use super::folds::opens_around;
use crate::cockpit::Where;
use crate::editor::spot::Spot;

const MOST_SOUGHT: usize = 2 * 1024 * 1024;

#[derive(Debug, Default)]
pub(super) struct Going {
    to: Option<Spot>,
    pub(super) shows: Option<usize>,
    edited: Option<Where>,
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

    pub fn shows_where_it_goes(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let (Some(place), Some(field)) = (self.going.shows, self.field().cloned()) else {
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
    }
}
