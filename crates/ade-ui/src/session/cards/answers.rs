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
    let words_start_with_the_text = -press::TIGHT;
    h_flex()
        .flex_wrap()
        .gap(space::S1)
        .ml(words_start_with_the_text)
        .children(buttons)
}

pub(super) fn decide(first: Vec<Button>, widening: Vec<Button>, lasting: Option<AnyElement>) -> Div {
    let part = |buttons: Vec<Button>| row(buttons).flex_none().max_w_full();
    let rows = h_flex()
        .w_full()
        .flex_wrap()
        .gap(space::S1)
        .child(part(first))
        .when(!widening.is_empty(), |rows| rows.child(part(widening)));
    v_flex()
        .w_full()
        .gap(space::S1)
        .child(rows)
        .children(lasting.map(|lasting| div().w_full().child(lasting)))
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
