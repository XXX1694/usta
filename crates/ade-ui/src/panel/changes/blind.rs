use ade_core::SessionId;
use ade_words as say;
use gpui_kit::component::button::Button;
use gpui_kit::component::{ActiveTheme, h_flex};
use gpui_kit::prelude::*;
use gpui_kit::{Context, SharedString, TestSupportExt, div};

use crate::ids;
use crate::panel::Panel;
use crate::tokens::{Type, space};
use crate::words::Words as _;

pub(super) fn not_followed(session: SessionId, cx: &Context<Panel>) -> impl IntoElement + use<> {
    let theme = cx.theme();
    h_flex()
        .id(ids::CHANGES_NOT_FOLLOWED)
        .flex_none()
        .items_start()
        .pl(space::S5)
        .pr(space::S3)
        .py(space::S2)
        .gap(space::S2)
        .border_t_1()
        .border_color(theme.border)
        .type_meta()
        .child(
            div()
                .flex_1()
                .min_w_0()
                .py(space::S1)
                .text_color(theme.muted_foreground)
                .child(SharedString::from(say::panel::not_followed_live())),
        )
        .child(
            Button::new(ids::CHANGES_READ_ANEW)
                .label(say::project::refresh())
                .word(theme.foreground, cx)
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.cockpit
                        .update(cx, |cockpit, cx| cockpit.reads_git_anew(session, cx));
                })),
        )
        .test_support()
}
