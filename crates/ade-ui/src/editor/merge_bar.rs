use ade_core::SessionId;
use ade_git::Merging;
use ade_words as say;
use gpui_kit::base::TestTextExt as _;
use gpui_kit::component::button::Button;
use gpui_kit::component::{ActiveTheme, h_flex};
use gpui_kit::prelude::*;
use gpui_kit::{Context, TestSupportExt, div};

use super::page::CodePage;
use super::page::saving::word_of_the_end;
use crate::tokens::{Type, size, space};
use crate::widgets::Idle as _;
use crate::words::Words as _;
use crate::{fill, ids};

pub(super) struct Shown<'a> {
    pub(super) session: SessionId,
    pub(super) merging: &'a Merging,
    pub(super) is_busy: bool,
    pub(super) has_an_agent_at_work: bool,
    pub(super) is_at_an_open_file: bool,
    pub(super) is_at_a_parted_file: bool,
    pub(super) has_unsaved: bool,
    pub(super) asks: String,
}

pub(super) fn bar(shown: &Shown<'_>, cx: &Context<CodePage>) -> impl IntoElement + use<> {
    let Shown {
        session,
        merging,
        is_busy,
        has_an_agent_at_work,
        is_at_an_open_file,
        is_at_a_parted_file,
        has_unsaved,
        ref asks,
    } = *shown;
    let rests = is_busy || has_an_agent_at_work;
    let is_whole = merging.is_whole();
    let count = say::code::files_settled(merging.settled.len(), merging.files());
    let gives_up = Button::new(ids::MERGE_GIVE_UP)
        .label(say::code::give_up())
        .when(has_an_agent_at_work, |button| {
            button.tooltip(say::code::when_the_agent_stops())
        })
        .control(cx)
        .idle(cx, rests)
        .on_click(cx.listener(move |page, _, window, cx| {
            page.asks_to_give_up_the_merge(session, window, cx);
        }));
    let asks = Button::new(ids::MERGE_ASK)
        .label(asks.clone())
        .control(cx)
        .on_click(cx.listener(move |page, _, window, cx| {
            page.gives_the_merge_to_the_agent(session, window, cx);
        }));
    let onwards = match is_at_a_parted_file {
        true => say::code::next_file(),
        false => say::code::to_the_conflict(),
    };
    let next = Button::new(ids::MERGE_NEXT_FILE)
        .label(onwards)
        .offered(cx.theme().foreground, cx)
        .on_click(cx.listener(move |page, _, window, cx| {
            page.goes_to_the_next_parted(session, window, cx);
        }));
    let finish = Button::new(ids::MERGE_FINISH)
        .label(word_of_the_end(has_an_agent_at_work, has_unsaved))
        .commit(!is_whole || rests, cx)
        .on_click(
            cx.listener(move |page, _, window, cx| page.finishes_the_merge(session, window, cx)),
        );
    let leading = h_flex()
        .gap_x(space::S2)
        .min_w_0()
        .child(
            div()
                .min_w_0()
                .truncate()
                .type_meta()
                .text_color(cx.theme().foreground)
                .child(say::code::merging_with(&merging.other)),
        )
        .child(
            div()
                .id(ids::MERGE_SETTLED)
                .flex_none()
                .type_note()
                .tabular()
                .text_color(fill::idle(cx))
                .test_text(count.clone())
                .child(count)
                .test_support(),
        );
    let leading = h_flex()
        .flex_auto()
        .max_w_full()
        .gap_x(space::S2)
        .justify_between()
        .child(leading)
        .child(gives_up.flex_none());
    let actions = h_flex()
        .ml_auto()
        .max_w_full()
        .justify_end()
        .flex_wrap()
        .gap_x(space::S1)
        .when(!is_whole && !is_at_an_open_file, |row| row.child(next))
        .when(!is_whole, |row| row.child(asks))
        .child(finish);
    h_flex()
        .id(ids::MERGE_BAR)
        .flex_none()
        .w_full()
        .min_h(size::ROW)
        .px(space::S4)
        .py(space::S0_5)
        .flex_wrap()
        .gap_x(space::S2)
        .gap_y(space::S1)
        .child(leading)
        .child(actions)
        .test_support()
}
