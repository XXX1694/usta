use ade_words as say;
use gpui_kit::assets::IconName;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::{ActiveTheme, Sizable as _, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{Context, TestSupportExt, div};

use super::losing::{Loss, both_ways};
use super::page::CodePage;
use super::reasons::{Act, Told};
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
    losses: Option<&[Loss; 2]>,
    cx: &Context<CodePage>,
) -> impl IntoElement + use<> {
    let acts = [Act::KeepAllMine, Act::TakeAllOthers];
    let losses = losses.filter(|_| told.acts == acts);
    let drops = losses.and_then(|losses| {
        let names = acts.map(|act| act.label(who));
        both_ways(
            ids::CODE_REASON,
            names.each_ref().map(|name| &**name),
            losses,
            cx,
        )
    });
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
    let row = h_flex()
        .w_full()
        .min_h(size::ROW)
        .py(space::S1)
        .gap(space::S2)
        .children(waits)
        .child(
            div()
                .flex_1()
                .min_w_0()
                .type_meta()
                .text_color(cx.theme().foreground)
                .child(told.words),
        )
        .children(pager)
        .children(acts)
        .children(more);
    v_flex()
        .id(ids::CODE_REASON)
        .flex_none()
        .w_full()
        .px(space::S4)
        .bg(fill::inset(cx))
        .child(row)
        .children(drops.map(|drops| drops.pb(space::S2)))
        .test_support()
}
