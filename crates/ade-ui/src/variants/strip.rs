use ade_core::{GroupState, SessionId, VariantsDo};
use ade_words as say;
use gpui_kit::assets::IconName;
use gpui_kit::base::TestTextExt as _;
use gpui_kit::component::button::Button;
use gpui_kit::component::{ActiveTheme, h_flex};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, Entity, SharedString, TestSupportExt, div};

use super::words::day;
use crate::cockpit::Cockpit;
use crate::ids;
use crate::tokens::{Type, press, size, space};
use crate::widgets::inline_icon;
use crate::words::Words as _;

pub(crate) fn way_back(cockpit: &Entity<Cockpit>, session: SessionId, cx: &App) -> Option<Button> {
    let ways = cockpit.read(cx).state().ways();
    let group = ways.of_session(session)?;
    let own = group.of_session(session)?;
    if group.is_decided() && group.chosen == Some(own.no) {
        return None;
    }
    let label = say::variants::back_to_the_variants(own.no, group.variants.len());
    let (cockpit, id) = (cockpit.clone(), group.id);
    Some(
        Button::new(ids::VARIANTS_BACK)
            .icon(inline_icon(IconName::ArrowLeft))
            .label(label)
            .tooltip(say::variants::compare_variants())
            .word(cx.theme().muted_foreground, cx)
            .on_click(move |_, _, cx| {
                cockpit.update(cx, |cockpit, cx| cockpit.open_variants(id, cx));
            }),
    )
}

pub(crate) fn after_the_choice(
    cockpit: &Entity<Cockpit>,
    session: SessionId,
    cx: &App,
) -> Option<AnyElement> {
    let view = cockpit.read(cx);
    let group = view.state().ways().of_session(session)?;
    let own = group.of_session(session)?;
    let is_taken = group.state == GroupState::Chosen && group.chosen == Some(own.no);
    let chosen_at = group.chosen_at.filter(|_| is_taken)?;
    let known = view.state().session(session)?;
    let has_gone_on = known.turn_started_at.is_some_and(|at| at > chosen_at);
    let until = group.keep_until.filter(|_| !has_gone_on)?;
    let told = SharedString::from(say::variants::goes_on(own.no, day(until)));
    let (thinks, id) = (cockpit.clone(), group.id);
    let again = Button::new(ids::VARIANTS_RETHINK)
        .label(say::variants::change_my_mind())
        .word(cx.theme().foreground, cx)
        .flex_none()
        .mr(-press::PAD)
        .on_click(move |_, _, cx| {
            thinks.update(cx, |cockpit, cx| {
                cockpit.tells_the_variants(VariantsDo::Rethink(id), cx);
                cockpit.open_variants(id, cx);
            });
        });
    let strip = h_flex()
        .id(ids::VARIANTS_STRIP)
        .w_full()
        .min_h(size::ROW)
        .py(space::S1)
        .gap(space::S3)
        .child(
            div()
                .min_w_0()
                .flex_1()
                .type_meta()
                .text_color(cx.theme().muted_foreground)
                .child(told.clone())
                .test_text(told),
        )
        .child(again)
        .test_support();
    Some(strip.into_any_element())
}
