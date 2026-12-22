mod asker;
mod body;
mod face;
mod held;
mod permission;
mod question;

pub(crate) use face::{Face, actions, face};
pub(crate) use held::Held;
pub(super) use held::{HeldCards, room};
pub(super) use permission::permission;
pub(super) use question::question;

use gpui_kit::component::{StyledExt, h_flex};
use gpui_kit::prelude::*;
use gpui_kit::{Div, SharedString, div};

use crate::tokens::{Type, size, space};

fn title_row(mark: impl IntoElement, title: impl Into<SharedString>) -> Div {
    h_flex()
        .w_full()
        .items_start()
        .gap(space::S2)
        .type_body()
        .child(
            h_flex()
                .flex_none()
                .h(size::TITLE_LINE)
                .items_center()
                .child(mark),
        )
        .child(div().min_w_0().font_medium().child(title.into()))
}
