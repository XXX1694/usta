use ade_core::{EventId, SessionId};
use ade_words as say;
use gpui_kit::component::button::Button;
use gpui_kit::component::{ActiveTheme, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, ClickEvent, Context, Div, div};

use super::super::SessionView;
use crate::ids;
use crate::tokens::{press, space};
use crate::widgets::Idle as _;
use crate::words::Words as _;

pub(crate) struct Answers {
    pub first: Vec<Button>,
    pub widening: Vec<Button>,
    pub send: Option<Button>,
}

fn row(buttons: impl IntoIterator<Item = Button>) -> Div {
    h_flex().flex_wrap().gap(space::S1).children(buttons)
}

pub(super) fn decide(first: Vec<Button>, widening: Vec<Button>, lasting: Option<AnyElement>) -> Div {
    let words_start_with_the_text = -press::TIGHT;
    let rows = h_flex()
        .w_full()
        .flex_wrap()
        .items_start()
        .gap(space::S1)
        .ml(words_start_with_the_text)
        .child(row(first).flex_none().max_w_full());
    let told = lasting.map(|lasting| div().w_full().pl(press::TIGHT).child(lasting));
    let all = v_flex().w_full().gap(space::S1);
    if widening.is_empty() {
        let under = told.map(|told| told.ml(words_start_with_the_text));
        return all.child(rows).children(under);
    }
    let wider = v_flex()
        .max_w_full()
        .gap(space::S1)
        .when(told.is_some(), |wider| wider.flex_1().min_w(press::LASTING))
        .child(row(widening))
        .children(told);
    all.child(rows.child(wider))
}

pub(super) fn sends(
    id: EventId,
    (session_id, request_id): (SessionId, &str),
    sent: bool,
    cx: &Context<SessionView>,
) -> Button {
    let request = (id, session_id, request_id.to_owned());
    Button::new(ids::permission_action(id, "send"))
        .px(press::TIGHT)
        .label(say::cards::send())
        .word(cx.theme().foreground, cx)
        .idle(cx, sent)
        .on_click(cx.listener(move |this, click: &ClickEvent, window, cx| {
            this.refuse_with_words(&request, Some(click), window, cx);
        }))
}

pub(super) fn into_auto(id: EventId, is_shut: bool, cx: &App) -> Button {
    Button::new(ids::permission_action(id, "auto"))
        .px(press::TIGHT)
        .label(say::cards::switch_to_auto())
        .tooltip(say::cards::claude_decides_from_here())
        .word(cx.theme().muted_foreground, cx)
        .idle(cx, is_shut)
}
