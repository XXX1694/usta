mod asker;
mod body;
mod face;
mod held;
mod keys;
mod permission;
mod question;

pub(crate) use face::{Face, actions, face};
pub(crate) use held::Held;
pub(super) use held::{HeldCards, room};
pub(super) use permission::permission;
pub(super) use question::question;

use gpui_kit::component::button::Button;
use gpui_kit::component::{StyledExt, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{App, Div, SharedString, div};

use crate::surface::Card as _;
use crate::tokens::{Type, radius, size, space};

fn frame(waiting: bool, cx: &App) -> Div {
    v_flex()
        .w_full()
        .gap(space::S3)
        .waiting_card(waiting, cx)
        .rounded(radius::XL)
}

fn title_row(mark: impl IntoElement, title: impl Into<SharedString>) -> Div {
    h_flex()
        .w_full()
        .items_start()
        .gap(space::S2)
        .child(
            h_flex()
                .flex_none()
                .h(size::TITLE_LINE)
                .items_center()
                .child(mark),
        )
        .child(
            v_flex()
                .flex_1()
                .min_w_0()
                .child(div().w_full().type_body().font_medium().child(title.into())),
        )
}

fn footer(buttons: impl IntoIterator<Item = Button>) -> Div {
    h_flex()
        .w_full()
        .justify_end()
        .gap(space::S2)
        .children(buttons)
}
