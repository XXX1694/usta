use gpui_kit::assets::IconName;
use gpui_kit::component::button::Button;
use gpui_kit::component::{ActiveTheme, h_flex};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, Context, Div, FollowMode, canvas, div};

use super::SessionView;
use crate::ids;
use crate::tokens::{press, size};
use crate::widgets::inline_icon;
use crate::words::Words as _;

const HINT: &str = "Jump to the latest";
const LATEST: &str = "Latest";

impl SessionView {
    pub fn jump_to_latest(&mut self, cx: &mut Context<Self>) {
        self.list.set_follow_mode(FollowMode::Tail);
        self.list.scroll_to_end();
        cx.notify();
    }
}

pub fn jump_button(cx: &App) -> Button {
    Button::new(ids::JUMP_TO_LATEST)
        .icon(inline_icon(IconName::ArrowDown))
        .label(LATEST)
        .word(cx.theme().foreground, cx)
        .tooltip(HINT)
}

pub(super) fn jump(view: &SessionView, cx: &Context<SessionView>) -> Option<Div> {
    if view.follows_the_end() {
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
            if settled && list.is_following_tail() != following {
                window.defer(cx, move |_, cx| entity.update(cx, |_, cx| cx.notify()));
            }
        },
        |_, (), _, _| {},
    )
    .absolute()
    .size_0()
    .into_any_element()
}
