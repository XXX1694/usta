use ade_core::{EventId, SessionId, UserReply};
use ade_words as say;
use gpui_kit::component::ActiveTheme;
use gpui_kit::component::button::Button;
use gpui_kit::prelude::*;
use gpui_kit::{App, ClickEvent, Entity, Window};

use crate::cockpit::Cockpit;
use crate::dialogs::{Question, Weight, ask};
use crate::ids;
use crate::tokens::press;
use crate::widgets::Idle as _;
use crate::words::Words as _;

fn confirm(cockpit: Entity<Cockpit>, session_id: SessionId, window: &mut Window, cx: &mut App) {
    let question = Question {
        title: say::strangers::trust_the_text().into(),
        note: say::strangers::runs_in_auto_again().into(),
        answer: say::strangers::stop_asking_now(),
        weight: Weight::Usual,
    };
    ask(question, window, cx, move |_, cx| {
        let reply = UserReply::TrustsTheText { session_id };
        cockpit.read(cx).reply(reply);
    });
}

pub(super) fn stops_asking(
    card: EventId,
    session_id: SessionId,
    cockpit: Entity<Cockpit>,
    sent: bool,
    cx: &App,
) -> Button {
    Button::new(ids::permission_action(card, "trust"))
        .px(press::TIGHT)
        .label(say::strangers::stop_asking())
        .word(cx.theme().muted_foreground, cx)
        .idle(cx, sent)
        .on_click(move |_: &ClickEvent, window, cx| {
            confirm(cockpit.clone(), session_id, window, cx);
        })
}
