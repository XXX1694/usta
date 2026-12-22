use gpui_kit::assets::IconName;
use gpui_kit::component::ActiveTheme;
use gpui_kit::component::button::{Button, ButtonRounded};
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, App, Context, Div, FollowMode, canvas, div, linear_color_stop, linear_gradient,
};

use super::SessionView;
use crate::ids;
use crate::tokens::{size, space};

const HINT: &str = "Jump to the latest";

impl SessionView {
    pub fn jump_to_latest(&mut self, cx: &mut Context<Self>) {
        self.list.set_follow_mode(FollowMode::Tail);
        self.list.scroll_to_end();
        cx.notify();
    }
}

pub fn jump_button() -> Button {
    Button::new(ids::JUMP_TO_LATEST)
        .outline()
        .rounded(ButtonRounded::Size(size::ROW))
        .icon(IconName::ArrowDown)
        .tooltip(HINT)
}

pub fn lifted(button: Button, cx: &App) -> Div {
    div()
        .flex_none()
        .block_mouse_except_scroll()
        .rounded(size::ROW)
        .bg(cx.theme().popover)
        .child(button)
}

pub(super) fn fade_out(cx: &App) -> Div {
    let canvas = cx.theme().background;
    div()
        .absolute()
        .bottom_0()
        .left_0()
        .right(space::S4)
        .h(space::S4)
        .bg(linear_gradient(
            0.,
            linear_color_stop(canvas, 0.),
            linear_color_stop(canvas.opacity(0.), 1.),
        ))
}

fn floating() -> Div {
    div()
        .absolute()
        .bottom(space::S2)
        .left_0()
        .right_0()
        .flex()
        .justify_center()
}

pub(super) fn watched(view: &SessionView, cx: &Context<SessionView>) -> [AnyElement; 2] {
    let following = view.list.is_following_tail();
    let settled = !view.folds.moving(cx);
    let list = view.list.clone();
    let entity = cx.entity();
    let watch = canvas(
        move |_, window, cx| {
            if settled && list.is_following_tail() != following {
                window.defer(cx, move |_, cx| entity.update(cx, |_, cx| cx.notify()));
            }
        },
        |_, (), _, _| {},
    )
    .absolute()
    .size_0()
    .into_any_element();
    let button = if following {
        div().into_any_element()
    } else {
        floating()
            .child(lifted(
                jump_button().on_click(cx.listener(|view, _, _, cx| view.jump_to_latest(cx))),
                cx,
            ))
            .into_any_element()
    };
    [watch, button]
}
