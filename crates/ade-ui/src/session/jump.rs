use gpui_kit::assets::IconName;
use gpui_kit::component::ActiveTheme;
use gpui_kit::component::button::Button;
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, App, Context, Div, FollowMode, canvas, div, linear_color_stop, linear_gradient,
};

use super::SessionView;
use super::sheet::Sheet;
use crate::ids;
use crate::surface::Card as _;
use crate::tokens::{radius, sheet as paper, space};
use crate::words::Words as _;

const LATEST: &str = "Latest";
const HINT: &str = "Jump to the latest";

impl SessionView {
    pub fn jump_to_latest(&mut self, cx: &mut Context<Self>) {
        self.list.set_follow_mode(FollowMode::Tail);
        self.list.scroll_to_end();
        cx.notify();
    }
}

pub fn jump_button(cx: &App) -> Button {
    Button::new(ids::JUMP_TO_LATEST)
        .word(cx.theme().foreground, cx)
        .icon(IconName::ArrowDown)
        .tooltip(HINT)
}

pub fn lifted(button: Button, cx: &App) -> Div {
    div()
        .flex_none()
        .block_mouse_except_scroll()
        .slip(cx)
        .rounded(radius::LG)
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

fn floating(sheet: Sheet, button: Button, cx: &App) -> Div {
    let foot = div().absolute().bottom(space::S2).left_0().right_0();
    if sheet.annotated() {
        let note = lifted(button.label(LATEST), cx).mr(-space::S2);
        return foot.child(sheet.row(Some(note.into_any_element()), div()));
    }
    foot.flex()
        .justify_end()
        .pr(paper::EDGE)
        .child(lifted(button, cx))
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
        let jump = jump_button(cx).on_click(cx.listener(|view, _, _, cx| view.jump_to_latest(cx)));
        floating(view.sheet(), jump, cx).into_any_element()
    };
    [watch, button]
}
