use ade_words as say;
use gpui_kit::assets::IconName;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::{ActiveTheme, Sizable as _, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{Context, Role, SharedString, TestSupportExt, div};

use super::losing::{Losses, both_ways};
use super::page::CodePage;
use super::reasons::{Act, Told};
use super::sides::Names;
use crate::tokens::{Type, size, space, width};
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

fn all_of_a_side(act: Act, names: &Names) -> Option<SharedString> {
    let [mine, theirs] = &names.all;
    match act {
        Act::KeepAllMine => Some(mine.clone()),
        Act::TakeAllOthers => Some(theirs.clone()),
        _ => None,
    }
}

pub(super) fn reason(
    told: Told,
    who: Option<&str>,
    of_the_merge: Option<(&Losses, &Names)>,
    cx: &Context<CodePage>,
) -> impl IntoElement + use<> {
    let label = |act: Act| {
        let of_a_side = of_the_merge.and_then(|(_, names)| all_of_a_side(act, names));
        of_a_side.unwrap_or_else(|| act.label(who))
    };
    let everywhere = [Act::KeepAllMine, Act::TakeAllOthers];
    let losses = of_the_merge.filter(|_| told.acts == everywhere);
    let drops = losses.and_then(|(losses, _)| {
        let names = everywhere.map(label);
        let names = names.each_ref().map(|name| &**name);
        both_ways(ids::CODE_REASON, names, &losses.all, cx)
    });
    let places = told.place.map(|(_, places)| places);
    let acts = told.acts.iter().enumerate().map(|(place, act)| {
        let act = *act;
        let button = Button::new(ids::code_act(place)).label(label(act));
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
    let whole = told.words.clone();
    let words = h_flex()
        .flex_1()
        .min_w(width::LANE_TOLD)
        .gap(space::S2)
        .children(waits)
        .child(
            div()
                .min_w_0()
                .type_meta()
                .text_color(cx.theme().foreground)
                .child(told.words),
        )
        .children(more);
    let answers = h_flex()
        .min_w_0()
        .flex_wrap()
        .gap(space::S2)
        .children(pager)
        .children(acts);
    let row = h_flex()
        .w_full()
        .min_h(size::ROW)
        .py(space::S1)
        .flex_wrap()
        .gap_x(space::S2)
        .gap_y(space::S1)
        .child(words)
        .child(answers);
    v_flex()
        .id(ids::CODE_REASON)
        .role(Role::Group)
        .aria_label(whole)
        .flex_none()
        .w_full()
        .px(space::S4)
        .bg(fill::inset(cx))
        .child(row)
        .children(drops.map(|drops| drops.pb(space::S2)))
        .test_support()
}
