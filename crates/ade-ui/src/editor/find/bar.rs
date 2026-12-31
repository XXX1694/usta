use ade_words as say;
use gpui_kit::assets::IconName;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::input::{Input, InputState};
use gpui_kit::component::{ActiveTheme, Selectable as _, Sizable as _, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, Context, Entity, KeyDownEvent, TestSupportExt, Window, div};

use super::{Finding, Switch};
use crate::editor::page::CodePage;
use crate::theme::layout;
use crate::tokens::{Type, size, space};
use crate::voice::{Spoken as _, Spot};
use crate::words::Words as _;
use crate::{fill, ids};

fn field(
    id: &'static str,
    state: &Entity<InputState>,
    hint: &'static str,
    ink: gpui_kit::Hsla,
    cx: &App,
) -> AnyElement {
    h_flex()
        .id(id)
        .flex_1()
        .min_w_0()
        .border_b(layout::HAIRLINE)
        .border_color(ink)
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
    finding: &Finding,
    switch: Switch,
    (id, letters, told): (&'static str, &'static str, &'static str),
    cx: &Context<CodePage>,
) -> Button {
    Button::new(id)
        .ghost()
        .xsmall()
        .label(letters)
        .selected(finding.is_on(switch))
        .tooltip(told)
        .on_click(cx.listener(move |page, _, _, cx| page.switches(switch, cx)))
}

fn step(
    id: &'static str,
    icon: IconName,
    told: &'static str,
    by: isize,
    cx: &Context<CodePage>,
) -> Button {
    Button::new(id)
        .ghost()
        .xsmall()
        .icon(icon)
        .tooltip(told)
        .on_click(cx.listener(move |page, _, _, cx| page.goes_to_a_found_place(by, cx)))
}

fn on_a_key(
    page: &mut CodePage,
    event: &KeyDownEvent,
    window: &mut Window,
    cx: &mut Context<CodePage>,
) {
    if event.keystroke.key == "escape" {
        cx.stop_propagation();
        page.finds_no_more(window, cx);
    }
}

pub(in crate::editor) fn bar(
    finding: &Finding,
    cx: &Context<CodePage>,
) -> impl IntoElement + use<> {
    let has_words = !finding.words.read(cx).value().is_empty();
    let (at, all) = finding.count();
    let (told, ink) = match (finding.is_broken(), has_words && all == 0) {
        (true, _) => (say::code::expression_is_not_finished().to_owned(), true),
        (_, true) => ("0".to_owned(), true),
        _ if !has_words => (String::new(), false),
        _ => (say::code::place_of(at, all), false),
    };
    let ink = match ink {
        true => cx.theme().danger,
        false => cx.theme().border,
    };
    let line = || h_flex().w_full().h(size::ROW).px(space::S4).gap(space::S1);
    let switches = [
        (
            Switch::Case,
            (ids::FIND_CASE, "Aa", say::code::keep_the_case()),
        ),
        (
            Switch::Whole,
            (ids::FIND_WHOLE, "ab", say::code::whole_words()),
        ),
        (
            Switch::Expression,
            (ids::FIND_EXPRESSION, ".*", say::code::an_expression()),
        ),
    ];
    let fold = match finding.is_replacing() {
        true => IconName::ChevronDown,
        false => IconName::ChevronRight,
    };
    let first = line()
        .child(
            Button::new(ids::FIND_REPLACE)
                .ghost()
                .xsmall()
                .icon(fold)
                .tooltip(say::code::replace())
                .on_click(cx.listener(|page, _, _, cx| page.switches(Switch::Replace, cx))),
        )
        .child(field(
            ids::FIND_WORDS,
            &finding.words,
            say::code::find_in_the_file(),
            ink,
            cx,
        ))
        .child(
            div()
                .flex_none()
                .px(space::S2)
                .type_note()
                .tabular()
                .text_color(fill::idle(cx))
                .child(told),
        )
        .children(switches.map(|(which, face)| switch(finding, which, face, cx)))
        .child(step(
            ids::FIND_BEFORE,
            IconName::ChevronUp,
            say::code::place_before(),
            -1,
            cx,
        ))
        .child(step(
            ids::FIND_AFTER,
            IconName::ChevronDown,
            say::code::next_place(),
            1,
            cx,
        ))
        .child(
            Button::new(ids::FIND_CLOSE)
                .ghost()
                .xsmall()
                .icon(IconName::X)
                .tooltip(say::common::close())
                .on_click(cx.listener(|page, _, window, cx| page.finds_no_more(window, cx))),
        );
    let second = finding.is_replacing().then(|| {
        line()
            .child(div().flex_none().size(size::MARK))
            .child(field(
                ids::FIND_INSTEAD,
                &finding.instead,
                say::code::put_instead(),
                cx.theme().border,
                cx,
            ))
            .child(
                Button::new(ids::FIND_REPLACE_ALL)
                    .label(say::code::replace_all(all))
                    .control(cx)
                    .on_click(cx.listener(|page, _, window, cx| {
                        page.puts_instead_of_all(window, cx);
                    })),
            )
    });
    v_flex()
        .id(ids::FIND)
        .flex_none()
        .w_full()
        .bg(fill::inset(cx))
        .capture_key_down(cx.listener(on_a_key))
        .child(first)
        .children(second)
        .test_support()
}
