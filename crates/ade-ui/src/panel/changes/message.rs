use ade_core::SessionId;
use ade_words as say;
use gpui_kit::component::button::Button;
use gpui_kit::component::input::{Escape, MoveDown, Textarea};
use gpui_kit::component::{ActiveTheme, h_flex};
use gpui_kit::prelude::*;
use gpui_kit::{App, Context, Div, SharedString, TestSupportExt, div};

use super::next::Foot;
use crate::cockpit::GitView;
use crate::ids;
use crate::panel::Panel;
use crate::shortcuts::FocusComposer;
use crate::tokens::{Type, press, size};
use crate::voice::{Spoken as _, Spot};
use crate::words::Words as _;

fn has_lines_below(panel: &Panel, cx: &App) -> bool {
    let message = panel.review.message.read(cx);
    let written = message.value();
    written.contains('\n') && message.cursor() < written.len()
}

pub(super) fn message(panel: &Panel, cx: &Context<Panel>) -> impl IntoElement + use<> {
    let line = match panel.review.writes {
        true => cx.theme().ring,
        false => cx.theme().input,
    };
    let field = Textarea::new(&panel.review.message)
        .aria_label(say::panel::commit_message())
        .appearance(false)
        .type_body();
    let spot = Spot::of(ids::CHANGES_MESSAGE, panel.page_of_the_message(cx));
    let is_empty = panel.review.message.read(cx).value().is_empty();
    let proposed = panel.review.proposed.as_ref().filter(|_| is_empty);
    let named = proposed.map(|proposed| stands_for_it(proposed.subject.clone(), cx));
    div()
        .id(ids::CHANGES_MESSAGE)
        .relative()
        .flex_1()
        .min_w_0()
        .border_b_1()
        .border_color(line)
        .on_action(|_: &Escape, window, cx| {
            window.dispatch_action(Box::new(FocusComposer), cx);
        })
        .capture_action(cx.listener(|panel, _: &MoveDown, window, cx| {
            if has_lines_below(panel, cx) {
                return;
            }
            window.focus(panel.review.walk.focus(), cx);
            cx.stop_propagation();
            cx.notify();
        }))
        .child(div().ml(-size::FIELD_INSET).child(field))
        .children(named)
        .spoken(spot, cx)
        .test_support()
}

fn stands_for_it(subject: String, cx: &App) -> Div {
    let line = div()
        .min_w_0()
        .truncate()
        .type_body()
        .text_color(cx.theme().muted_foreground)
        .child(SharedString::from(subject));
    div().absolute().inset_0().flex().items_center().child(line)
}

pub(super) fn offers_the_request(
    (panel, foot): (&Panel, &Foot),
    session: SessionId,
    view: &GitView,
    cx: &Context<Panel>,
) -> Option<impl IntoElement + use<>> {
    let is_on_its_way = panel.message_on_its_way(session, cx).is_some();
    let is_asked = foot.takes_a_message(view) && !is_on_its_way;
    panel.message_with_the_request(cx).filter(|_| is_asked)?;
    let add = Button::new(ids::CHANGES_ADD_THE_REQUEST)
        .label(say::panel::add_the_request())
        .word(cx.theme().muted_foreground, cx)
        .on_click(cx.listener(|panel, _, window, cx| panel.add_the_request(window, cx)));
    Some(h_flex().ml(-press::PAD).child(add))
}
