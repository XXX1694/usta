use ade_core::TimelineItem;
use gpui_kit::component::v_flex;
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, Context, Window, div};

use super::crew::Part;
use super::reader::Reading;
use super::{SessionView, cards, items};

impl SessionView {
    pub(super) fn render_item(
        &mut self,
        ix: usize,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let Some((item, place)) = self.item_at(ix, cx) else {
            return div().into_any_element();
        };
        let key = item.key();
        self.hold(&item, window, cx);
        self.wake_until_ready(key, window, cx);
        self.count_along(&item, cx);
        if let TimelineItem::Prompt(event) = &item {
            self.keep_paste(event);
            self.look_at_enclosed(event, cx);
        }
        if let Some(Part::Leads(crew)) = self.crew_at(ix, cx) {
            for member in crew.iter().map(|member| member.key()) {
                if self.is_expanded(member) {
                    self.readings
                        .entry(member)
                        .or_insert_with(|| Reading::new(cx));
                    self.page_room = cards::room(true, window);
                }
            }
        }
        let is_twice = self.is_told_below(&item, cx) || self.is_told_by_its_call(ix, &item, cx);
        let follows = matches!(self.crew_at(ix, cx), Some(Part::Follows));
        if self.is_silent(&item, cx) || is_twice || follows {
            let left = self.left_after(key, window, cx);
            let nothing = v_flex().w_full().children(left).into_any_element();
            return self.held(ix, &item, nothing, cx).into_any_element();
        }
        self.keep_text(&item, cx);
        self.keep_figure(&item, cx);
        let body = items::item(self, ix, &item, place, window, cx);
        let body = self.placed(&item, place, body, window, cx);
        let left = self.left_after(key, window, cx);
        let body = match left.is_empty() {
            true => body,
            false => v_flex()
                .w_full()
                .child(body)
                .children(left)
                .into_any_element(),
        };
        self.held(ix, &item, body, cx).into_any_element()
    }
}
