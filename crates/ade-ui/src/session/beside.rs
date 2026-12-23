use ade_core::{EventId, UserReply};
use gpui_kit::{Context, ListOffset, Pixels, Window};

use super::SessionView;

impl SessionView {
    pub fn go_to(&mut self, key: EventId, cx: &mut Context<Self>) -> bool {
        let state = self.cockpit.read(cx).state();
        let timeline = self.shown.and_then(|shown| state.timeline(shown));
        let place = timeline.and_then(|told| {
            let mut items = told.items().iter();
            items.position(|item| item.key() == key)
        });
        let Some(ix) = place else {
            return false;
        };
        if self.expanded.insert(key) {
            self.folds.mark(key, cx);
        }
        self.list.pause_following_tail();
        self.list.remeasure_items(ix..ix + 1);
        self.list.scroll_to(ListOffset {
            item_ix: ix,
            offset_in_item: Pixels::ZERO,
        });
        self.walk.go(key);
        cx.notify();
        true
    }

    pub(crate) fn answer_from_beside(
        &mut self,
        card: EventId,
        reply: UserReply,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.reply(card, reply, window, cx);
    }
}
