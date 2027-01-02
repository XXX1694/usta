use ade_core::{EventId, SessionId};
use ade_words as say;
use gpui_kit::component::button::Button;
use gpui_kit::component::{ActiveTheme, Placement, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, ClickEvent, Context, Div, FocusHandle, SharedString, div};

use super::super::SessionView;
use crate::ids;
use crate::tokens::{press, space};
use crate::widgets::Idle as _;
use crate::words::Words as _;

pub(crate) struct Answers {
    pub first: Vec<Button>,
    pub widening: Vec<Button>,
    pub remembered: Option<Button>,
    pub send: Option<Button>,
}

fn row(buttons: impl IntoIterator<Item = Button>) -> Div {
    h_flex().flex_wrap().gap(space::S1).children(buttons)
}

pub(super) fn decide(
    first: Vec<Button>,
    widening: Vec<Button>,
    remembered: Option<Button>,
    lasting: Option<AnyElement>,
    wide: &FocusHandle,
) -> Div {
    let words_start_with_the_text = -press::TIGHT;
    let mut told = lasting.map(|lasting| div().w_full().pl(press::TIGHT).child(lasting));
    let explained = remembered.is_some() && told.is_some();
    let remembered = remembered.map(|button| {
        let under = told.take();
        v_flex()
            .when(under.is_some(), |own| own.flex_1().min_w(press::LASTING))
            .max_w_full()
            .gap(space::S1)
            .child(row([button]).max_w_full())
            .children(under)
    });
    let part = || {
        h_flex()
            .flex_wrap()
            .items_start()
            .gap(space::S1)
            .max_w_full()
    };
    let wider = (!widening.is_empty() || remembered.is_some()).then(|| {
        part()
            .when(explained, |wider| wider.flex_1().min_w(press::LASTING))
            .track_focus(wide)
            .children(widening)
            .children(remembered)
    });
    let rows = part()
        .w_full()
        .ml(words_start_with_the_text)
        .child(row(first).max_w_full())
        .children(wider);
    let under = told.map(|told| told.ml(words_start_with_the_text));
    v_flex().w_full().gap(space::S1).child(rows).children(under)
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

pub(super) fn wrapping(button: Button, label: String) -> Button {
    let told = SharedString::from(label.clone());
    button
        .accessibility_label(label)
        .h_auto()
        .min_h(press::TALL)
        .py(space::S1)
        .max_w_full()
        .flex_shrink_1()
        .child(div().min_w_0().whitespace_normal().text_left().child(told))
}

pub(super) fn explained(button: Button, what_follows: impl Into<SharedString>) -> Button {
    button
        .tooltip(what_follows)
        .tooltip_placement(Placement::Bottom)
}

pub(super) fn into_auto(id: EventId, is_shut: bool, cx: &App) -> Button {
    let auto = Button::new(ids::permission_action(id, "auto"))
        .px(press::TIGHT)
        .label(say::cards::switch_to_auto());
    explained(auto, say::cards::claude_decides_from_here())
        .word(cx.theme().muted_foreground, cx)
        .idle(cx, is_shut)
}
