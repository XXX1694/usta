use ade_core::SessionId;
use ade_words as say;
use gpui_kit::component::button::Button;
use gpui_kit::component::{ActiveTheme, h_flex};
use gpui_kit::prelude::*;
use gpui_kit::{Context, SharedString, TestSupportExt};

use super::footer::quiet;
use crate::cockpit::GitView;
use crate::ids;
use crate::panel::Panel;
use crate::tokens::{press, space};
use crate::words::Words as _;

pub(super) fn set_aside(
    session: SessionId,
    view: &GitView,
    cx: &Context<Panel>,
) -> Option<impl IntoElement + use<>> {
    let file = view.set_aside().filter(|_| !view.files.is_empty())?;
    let told = SharedString::from(say::panel::stays_out(file));
    let adds = Button::new(ids::CHANGES_TAKE_ALONG)
        .label(say::panel::take_it_along())
        .word(cx.theme().foreground, cx)
        .mr(-press::PAD)
        .on_click(cx.listener(move |this, _, _, cx| {
            this.cockpit.update(cx, |cockpit, cx| {
                cockpit.takes_the_config_along(session, cx)
            });
        }));
    let row = h_flex()
        .id(ids::CHANGES_SET_ASIDE)
        .aria_label(told.clone())
        .w_full()
        .gap(space::S3)
        .child(quiet(told, cx).flex_1().min_w_0().truncate())
        .child(adds);
    Some(row.test_support())
}
