use ade_core::SessionId;
use ade_words as say;
use gpui_kit::component::ActiveTheme;
use gpui_kit::component::input::{Escape, Input, MoveDown};
use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::prelude::*;
use gpui_kit::{App, Context, SharedString, TestSupportExt, Window, div};

use super::footer::quiet;
use crate::cockpit::GitView;
use crate::ids;
use crate::panel::Panel;
use crate::shortcuts::FocusComposer;
use crate::tokens::{Type, review, size, space, width};
use crate::widgets::plain;

pub(super) fn message(panel: &Panel, cx: &Context<Panel>) -> impl IntoElement + use<> {
    let line = match panel.review.writes {
        true => cx.theme().ring,
        false => cx.theme().input,
    };
    let field = Input::new(&panel.review.message)
        .aria_label(say::panel::commit_message())
        .appearance(false)
        .type_body();
    div()
        .id(ids::CHANGES_MESSAGE)
        .flex_1()
        .min_w_0()
        .border_b_1()
        .border_color(line)
        .on_action(|_: &Escape, window, cx| {
            window.dispatch_action(Box::new(FocusComposer), cx);
        })
        .capture_action(cx.listener(|panel, _: &MoveDown, window, cx| {
            window.focus(panel.review.walk.focus(), cx);
            cx.stop_propagation();
            cx.notify();
        }))
        .child(div().ml(-size::FIELD_INSET).child(field))
        .test_support()
}

pub(super) fn body_of_the_commit(
    panel: &Panel,
    session: SessionId,
    view: &GitView,
    cx: &App,
) -> Option<impl IntoElement + use<>> {
    let is_on_its_way = panel.message_on_its_way(session, cx).is_some();
    let is_asked = !view.files.is_empty() && !is_on_its_way;
    let body = SharedString::from(panel.commit_body(cx).filter(|_| is_asked)?);
    let whole = body.clone();
    let line = quiet(body.clone(), cx)
        .id(ids::CHANGES_BODY)
        .aria_label(body)
        .pt(space::S2)
        .line_clamp(review::BODY_LINES)
        .tooltip(move |window, cx| {
            let whole = whole.clone();
            let page = move |_: &mut Window, _: &mut App| {
                div().max_w(width::TOAST).child(plain(whole.clone()))
            };
            Tooltip::element(page).build(window, cx)
        });
    Some(line.test_support())
}
