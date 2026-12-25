use ade_core::{EventId, SessionId, TimelineItem};
use gpui_kit::{App, Context, Entity};

use super::SessionView;
use crate::cockpit::Cockpit;
use crate::steady::{Names, SteadyList, steady_list};

fn rows<'a>(of: &Entity<Cockpit>, session: SessionId, cx: &'a App) -> &'a [TimelineItem] {
    let told = of.read(cx).state().timeline(session);
    told.map_or(&[], |told| told.items())
}

impl SessionView {
    fn names_of_the_rows(&self) -> Names<EventId> {
        let shown = self.shown;
        let (keys, places) = (self.cockpit.clone(), self.cockpit.clone());
        Names {
            key_at: Box::new(move |ix, cx| Some(rows(&keys, shown?, cx).get(ix)?.key())),
            place_of: Box::new(move |key, cx| {
                let told = places.read(cx).state().timeline(shown?)?;
                told.row_of(key)
            }),
        }
    }

    pub(super) fn rows_that_stand(&self, cx: &Context<Self>) -> SteadyList<EventId> {
        let row = cx.processor(Self::render_item);
        steady_list(&self.list, &self.steady, self.names_of_the_rows(), row)
            .free(self.folds.moving(cx) || self.crews_move(cx))
    }
}
