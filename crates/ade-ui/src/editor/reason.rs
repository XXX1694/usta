use ade_words as say;
use gpui_kit::assets::IconName;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::{ActiveTheme, Sizable as _, h_flex};
use gpui_kit::prelude::*;
use gpui_kit::{Context, TestSupportExt, div};

use super::page::CodePage;
use super::reasons::Told;
use crate::tokens::{Type, size, space};
use crate::widgets::dot;
use crate::words::Words as _;
use crate::{fill, ids};

fn step(id: &'static str, sign: IconName, by: isize, cx: &Context<CodePage>) -> Button {
    let label = match by > 0 {
        true => say::code::next_place(),
        false => say::code::place_before(),
    };
    Button::new(id)
        .ghost()
        .xsmall()
        .icon(sign)
        .text_color(fill::idle(cx))
        .tooltip(label)
        .on_click(cx.listener(move |page, _, _, cx| page.goes_to_a_place(by, cx)))
}

fn pager(place: (usize, usize), cx: &Context<CodePage>) -> impl IntoElement + use<> {
    let (at, all) = place;
    h_flex()
        .flex_none()
        .gap(space::S0_5)
        .type_note()
        .text_color(fill::idle(cx))
        .child(say::code::place_of(at, all))
        .child(step(ids::CODE_PLACE_BEFORE, IconName::ChevronLeft, -1, cx))
        .child(step(ids::CODE_PLACE_AFTER, IconName::ChevronRight, 1, cx))
}

pub(super) fn reason(
    told: Told,
    who: Option<&str>,
    cx: &Context<CodePage>,
) -> impl IntoElement + use<> {
    let places = told.place.map(|(_, places)| places);
    let acts = told.acts.iter().enumerate().map(|(place, act)| {
        let act = *act;
        let button = Button::new(ids::code_act(place)).label(act.label(who));
        let button = match act.is_first() {
            true => button.offered(cx.theme().foreground, cx),
            false => button.control(cx),
        };
        let undone = places.filter(|_| act.is_undone_by_a_key());
        let button = match undone {
            Some(places) => button.tooltip(say::code::in_this_file(places)),
            None => button,
        };
        button.on_click(cx.listener(move |page, _, window, cx| page.acts(act, window, cx)))
    });
    let waits = told.waits.then(|| dot(cx.theme().warning).flex_none());
    let pager = told.place.map(|place| pager(place, cx));
    let more = told.more.map(|more| {
        div()
            .flex_none()
            .type_note()
            .text_color(fill::idle(cx))
            .child(more)
    });
    h_flex()
        .id(ids::CODE_REASON)
        .flex_none()
        .w_full()
        .min_h(size::ROW)
        .px(space::S4)
        .py(space::S1)
        .gap(space::S2)
        .bg(fill::inset(cx))
        .children(waits)
        .child(
            div()
                .flex_1()
                .min_w_0()
                .text_ellipsis()
                .line_clamp(2)
                .type_meta()
                .text_color(cx.theme().foreground)
                .child(told.words),
        )
        .children(pager)
        .children(acts)
        .children(more)
        .test_support()
}
