use ade_words as say;
use gpui_kit::assets::IconName;
use gpui_kit::component::button::Button;
use gpui_kit::component::{ActiveTheme, h_flex};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, Context, Div, canvas, div};

use super::SessionView;
use crate::ids;
use crate::tokens::{answer, press, size};
use crate::widgets::inline_icon;
use crate::words::Words as _;

impl SessionView {
    pub fn jump_to_latest(&mut self, cx: &mut Context<Self>) {
        self.goes_to_the_end();
        cx.notify();
    }

    fn shows_its_last_line(&self, cx: &App) -> bool {
        let Some(last) = self.list.item_count().checked_sub(1) else {
            return true;
        };
        let item = self.item_at(last, cx).map(|(item, _)| item.key());
        let foot = item.and_then(|key| self.foot_of(last, key));
        foot.is_some_and(|(foot, _)| {
            foot <= self.list.viewport_bounds().bottom() + answer::A_BREATH
        })
    }

    pub(super) fn goes_on_below(&self, cx: &App) -> bool {
        !self.follows_the_end() && !self.shows_its_last_line(cx)
    }

    pub(super) fn has_more_below(&self, cx: &App) -> bool {
        self.goes_on_below(cx) && !self.stands_on_who_asks(cx)
    }
}

pub fn jump_button(cx: &App) -> Button {
    Button::new(ids::JUMP_TO_LATEST)
        .icon(inline_icon(IconName::ArrowDown))
        .label(say::session::latest())
        .word(cx.theme().foreground, cx)
        .tooltip(say::session::jump_to_latest())
}

pub(super) fn jump(view: &SessionView, cx: &Context<SessionView>) -> Option<Div> {
    if !view.has_more_below(cx) {
        return None;
    }
    let button = jump_button(cx).on_click(cx.listener(|view, _, _, cx| view.jump_to_latest(cx)));
    let end = h_flex().w_full().h(size::ROW).justify_end().child(
        div()
            .bg(cx.theme().background)
            .mr(-press::PAD)
            .child(button),
    );
    let lane = div().absolute().inset_0();
    Some(lane.child(view.sheet().row(None, end)))
}

pub(super) fn watched(view: &SessionView, cx: &Context<SessionView>) -> AnyElement {
    let following = view.list.is_following_tail();
    let has_more = view.has_more_below(cx);
    let settled = !view.folds.moving(cx) && !view.crews_move(cx) && view.settling.is_none();
    let list = view.list.clone();
    let entity = cx.entity();
    canvas(
        move |_, window, cx| {
            if entity.read(cx).cards_moved(cx) {
                let entity = entity.clone();
                window.defer(cx, move |_, cx| {
                    entity.update(cx, |view, cx| view.tell_of_the_cards(cx));
                });
            }
            if entity.read(cx).wants_earlier(cx) {
                let entity = entity.clone();
                window.defer(cx, move |_, cx| {
                    entity.update(cx, |view, cx| view.read_earlier(cx));
                });
            }
            let is_told = list.is_following_tail() == following
                && entity.read(cx).has_more_below(cx) == has_more;
            if settled && !is_told {
                window.defer(cx, move |_, cx| entity.update(cx, |_, cx| cx.notify()));
            }
        },
        |_, (), _, _| {},
    )
    .absolute()
    .size_0()
    .into_any_element()
}
