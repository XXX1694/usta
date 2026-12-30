use ade_files::search::AskError;
use ade_words as say;
use gpui_kit::assets::IconName;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::input::{Input, InputState};
use gpui_kit::component::{ActiveTheme, Selectable as _, Sizable as _, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, App, Context, Div, Entity, Hsla, Role, SharedString, TestSupportExt, div,
    uniform_list,
};

use super::super::page::CodePage;
use super::lines::row;
use super::{Hunt, MOST_PLACES, Switch};
use crate::theme::layout;
use crate::tokens::{Type, hunt as token, size, space};
use crate::voice::{Spoken as _, Spot};
use crate::words::Words as _;
use crate::{fill, ids};

fn line() -> Div {
    h_flex()
        .w_full()
        .h(size::ROW_LG)
        .px(space::S4)
        .gap(space::S2)
}

fn under_the_fold() -> Div {
    div().flex_none().size(size::MARK)
}

fn field(
    id: &'static str,
    state: &Entity<InputState>,
    hint: &'static str,
    (edge, quiet): (Hsla, Hsla),
    cx: &App,
) -> AnyElement {
    h_flex()
        .id(id)
        .flex_1()
        .min_w_0()
        .gap(space::S2)
        .border_b(layout::HAIRLINE)
        .border_color(edge)
        .child(
            div()
                .flex_none()
                .min_w(token::LABEL)
                .type_note()
                .text_color(quiet)
                .child(hint),
        )
        .child(
            div()
                .flex_1()
                .min_w_0()
                .child(Input::new(state).appearance(false).small().aria_label(hint)),
        )
        .spoken_in_a_line(Spot::line(id, state).sought(), cx)
        .test_support()
        .into_any_element()
}

fn switch(
    hunt: &Hunt,
    switch: Switch,
    (id, letters, told): (&'static str, &'static str, &'static str),
    cx: &Context<CodePage>,
) -> Button {
    Button::new(id)
        .ghost()
        .xsmall()
        .label(letters)
        .selected(hunt.is_on(switch))
        .tooltip(told)
        .on_click(cx.listener(move |page, _, _, cx| page.switches_the_hunt(switch, cx)))
}

fn told(hunt: &Hunt, cx: &App) -> (String, Hsla) {
    let (places, files) = hunt.model.count();
    let count = || say::code::in_so_many_files(files, say::code::so_many_places(places));
    let (danger, quiet) = (cx.theme().danger, fill::idle(cx));
    match hunt.trouble {
        Some(AskError::Nothing) => (String::new(), quiet),
        Some(AskError::Expression) => (say::code::expression_is_not_finished().to_owned(), danger),
        Some(AskError::Files) => (say::code::mask_is_not_finished().to_owned(), danger),
        None if hunt.is_running && hunt.is_old => (say::commands::searching().to_owned(), quiet),
        None if hunt.is_running => (say::code::searching_so_far(places), quiet),
        None if places == 0 => (say::code::not_found(hunt.words.read(cx).value()), quiet),
        None if places >= MOST_PLACES => (say::code::first_places(MOST_PLACES), quiet),
        None => (count(), quiet),
    }
}

fn head(hunt: &Hunt, cx: &Context<CodePage>) -> Div {
    let edge = (cx.theme().border, fill::idle(cx));
    let is_replacing = hunt.model.is_replacing();
    let fold = match is_replacing {
        true => IconName::ChevronDown,
        false => IconName::ChevronRight,
    };
    let first = line()
        .child(
            Button::new(ids::HUNT_REPLACE)
                .ghost()
                .xsmall()
                .icon(fold)
                .tooltip(say::code::replace())
                .on_click(cx.listener(|page, _, _, cx| {
                    page.switches_the_hunt(Switch::Replace, cx);
                })),
        )
        .child(field(
            ids::HUNT_WORDS,
            &hunt.words,
            say::code::find_in_the_project(),
            edge,
            cx,
        ))
        .child(switch(
            hunt,
            Switch::Case,
            (ids::HUNT_CASE, "Aa", say::code::keep_the_case()),
            cx,
        ))
        .child(switch(
            hunt,
            Switch::Whole,
            (ids::HUNT_WHOLE, "ab", say::code::whole_words()),
            cx,
        ))
        .child(switch(
            hunt,
            Switch::Expression,
            (ids::HUNT_EXPRESSION, ".*", say::code::an_expression()),
            cx,
        ))
        .child(
            Button::new(ids::HUNT_WHERE)
                .ghost()
                .xsmall()
                .icon(IconName::Ellipsis)
                .selected(hunt.is_on(Switch::Where))
                .tooltip(say::code::where_to_look())
                .on_click(cx.listener(|page, _, _, cx| {
                    page.switches_the_hunt(Switch::Where, cx);
                })),
        );
    let second = is_replacing.then(|| {
        line().child(under_the_fold()).child(field(
            ids::HUNT_INSTEAD,
            &hunt.instead,
            say::code::put_instead(),
            edge,
            cx,
        ))
    });
    let third = hunt.is_narrowed.then(|| {
        line()
            .child(under_the_fold())
            .child(field(
                ids::HUNT_ONLY,
                &hunt.only_in,
                say::code::only_in(),
                edge,
                cx,
            ))
            .child(field(
                ids::HUNT_EXCEPT,
                &hunt.except,
                say::code::except(),
                edge,
                cx,
            ))
    });
    v_flex()
        .flex_none()
        .w_full()
        .child(first)
        .children(second)
        .children(third)
}

fn count(hunt: &Hunt, cx: &Context<CodePage>) -> Div {
    let (words, ink) = told(hunt, cx);
    let (places, files) = hunt.model.chosen();
    let is_empty = hunt.instead.read(cx).value().is_empty();
    let is_ready = hunt.model.is_replacing() && !hunt.is_running && places > 0;
    let button = is_ready.then(|| {
        let label = match is_empty {
            true => say::code::delete_in_files(files, places.to_string()),
            false => say::code::replace_in_files(files, places.to_string()),
        };
        Button::new(ids::HUNT_SWAP)
            .label(label)
            .first(true, false, cx)
            .on_click(cx.listener(|page, _, window, cx| page.goes_on_to_swap(window, cx)))
    });
    line()
        .child(
            div()
                .id(ids::HUNT_COUNT)
                .flex_1()
                .min_w_0()
                .truncate()
                .type_note()
                .text_color(ink)
                .child(SharedString::from(words))
                .test_support(),
        )
        .children(button)
}

pub(in crate::editor) fn hunt(page: &CodePage, cx: &Context<CodePage>) -> Option<AnyElement> {
    let hunt = page.hunt()?;
    let rows = hunt.model.rows().len();
    let build = cx.processor(
        |page: &mut CodePage, range: std::ops::Range<usize>, _, cx| {
            let hunt = page.hunt.as_ref();
            let rows = hunt.map(|hunt| range.filter_map(|at| row(hunt, at, cx)).collect());
            rows.unwrap_or_default()
        },
    );
    let list = uniform_list(ids::HUNT_LIST, rows, build)
        .track_scroll(&hunt.scroll)
        .size_full();
    let swept = page.reason_of_the_swap().and_then(|reason| {
        let told = super::super::reasons::told(&[reason], None)?;
        Some(super::super::reason::reason(told, None, None, cx))
    });
    let page = v_flex()
        .id(ids::HUNT)
        .size_full()
        .pt(space::S2)
        .capture_key_down(cx.listener(CodePage::on_a_key_of_the_hunt))
        .children(swept)
        .child(head(hunt, cx))
        .child(count(hunt, cx))
        .child(
            div()
                .id(ids::HUNT_FOCUS)
                .flex_1()
                .min_h_0()
                .role(Role::List)
                .aria_label(say::code::find_in_the_project())
                .track_focus(&hunt.focus)
                .child(list),
        )
        .test_support();
    Some(page.into_any_element())
}
