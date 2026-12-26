use ade_core::SessionId;
use ade_words as say;
use gpui_kit::component::button::Button;
use gpui_kit::component::{ActiveTheme, h_flex};
use gpui_kit::prelude::*;
use gpui_kit::{Context, SharedString, TestSupportExt};

use super::footer::quiet;
use super::next::Foot;
use crate::ids;
use crate::panel::Panel;
use crate::tokens::{press, space};
use crate::words::Words as _;

pub(super) fn brings_it_in(
    panel: &Panel,
    session: SessionId,
    foot: &Foot,
    cx: &Context<Panel>,
) -> Option<impl IntoElement + use<>> {
    foot.pr.as_ref().filter(|pr| pr.is_merged())?;
    let (taking, _) = panel.cockpit.read(cx).taking_of(session)?;
    let (told, may_take) = taking.told(|| say::taking::still_old().to_owned())?;
    let told = SharedString::from(told);
    let take = may_take.then(|| {
        Button::new(ids::CHANGES_TAKE)
            .label(say::taking::take())
            .word(cx.theme().foreground, cx)
            .flex_none()
            .mr(-press::PAD)
            .on_click(cx.listener(move |panel, _, _, cx| {
                panel.cockpit.update(cx, |cockpit, cx| {
                    cockpit.takes_into_the_project(session, cx)
                });
            }))
    });
    let row = h_flex()
        .id(ids::CHANGES_TAKING)
        .aria_label(told.clone())
        .w_full()
        .pt(space::S2)
        .gap(space::S3)
        .child(quiet(told, cx).flex_1().min_w_0())
        .children(take);
    Some(row.test_support())
}
