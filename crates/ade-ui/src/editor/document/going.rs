use gpui_kit::{Context, Window};

use super::{Document, bringing};
use crate::editor::spot::Spot;

#[derive(Debug, Default)]
pub(super) struct Going {
    to: Option<Spot>,
    shows: Option<usize>,
}

impl Document {
    pub fn goes_to_a_spot(&mut self, spot: Spot, cx: &mut Context<Self>) {
        let Some(field) = self.field().cloned() else {
            self.going.to = Some(spot);
            return;
        };
        let place = spot.place_in(field.read(cx).text());
        field.update(cx, |field, cx| {
            field.set_selected_range(place.clone(), cx);
        });
        self.going.shows = Some(place.start);
        cx.notify();
    }

    pub(super) fn goes_on(&mut self, cx: &mut Context<Self>) {
        if let Some(spot) = self.going.to.take() {
            self.goes_to_a_spot(spot, cx);
        }
    }

    pub fn shows_where_it_goes(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let (Some(place), Some(field)) = (self.going.shows, self.field().cloned()) else {
            return;
        };
        if field.read(cx).line_height().is_some() {
            self.going.shows = None;
            bringing::shows(&field, place, cx);
        } else {
            cx.on_next_frame(window, |_, _, cx| cx.notify());
        }
    }
}
