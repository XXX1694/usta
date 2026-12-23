use ade_core::{EventId, UserReply};
use gpui_kit::component::ActiveTheme;
use gpui_kit::component::button::Button;
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, Context, ListOffset, Pixels, Window};

use super::SessionView;
use crate::cockpit::PanelTab;
use crate::ids;
use crate::words::Words as _;

const SHOW_THE_TEAM: &str = "Show the team";

impl SessionView {
    pub(super) fn way_to_the_team(&self, cx: &Context<Self>) -> Option<AnyElement> {
        let cockpit = self.cockpit.read(cx);
        let is_in_sight = cockpit.panel_shown() && cockpit.panel_tab() == PanelTab::Team;
        cockpit.team().filter(|_| !is_in_sight)?;
        let button = Button::new(ids::SESSION_TEAM)
            .label(SHOW_THE_TEAM)
            .word(cx.theme().muted_foreground, cx)
            .on_click(cx.listener(|this, _, _, cx| {
                this.cockpit.update(cx, |cockpit, cx| {
                    cockpit.show_team(cx);
                });
            }));
        Some(button.into_any_element())
    }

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
