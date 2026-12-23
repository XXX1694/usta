use ade_core::{AgentKind, TaskSession};
use gpui_kit::component::button::Button;
use gpui_kit::component::{ActiveTheme, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, Entity, TestSupportExt, div};

use crate::cockpit::{Cockpit, nothing_was_said};
use crate::first_tasks;
use crate::ids;
use crate::tokens::{Type, space, width};
use crate::words::Words as _;

const IN_TERMINAL: &str = "Runs in the terminal";
const OPEN_TERMINAL: &str = "Open terminal";
const ASK: &str = "What should Claude do first?";
const NOTHING_LEFT: &str = "No messages";

fn state(cockpit: &Cockpit, session: &TaskSession, cx: &App) -> (Option<&'static str>, bool) {
    let runs = cockpit.has_agent(session.id, cx);
    if session.agent != AgentKind::Claude || !runs && session.is_active() {
        return (Some(IN_TERMINAL), true);
    }
    if runs {
        let is_untouched = cockpit.queued_for(session.id) == 0;
        return (is_untouched.then_some(ASK), false);
    }
    let is_told_below = session.trouble.is_some() || nothing_was_said(session);
    ((!is_told_below).then_some(NOTHING_LEFT), false)
}

pub(super) fn blank(cockpit: &Entity<Cockpit>, session: &TaskSession, cx: &App) -> AnyElement {
    let (sentence, opens) = state(cockpit.read(cx), session, cx);
    let examples = (sentence == Some(ASK))
        .then(|| first_tasks::examples(cockpit, session, cx))
        .flatten();
    let cockpit = cockpit.clone();
    v_flex()
        .id(ids::SESSION_BLANK)
        .flex_1()
        .min_h_0()
        .items_center()
        .justify_center()
        .gap(space::S3)
        .type_prose()
        .text_color(cx.theme().muted_foreground)
        .children(sentence.map(|said| {
            div()
                .max_w(width::SAMPLE)
                .text_center()
                .when(said == ASK, |asked| {
                    asked.type_title().text_color(cx.theme().foreground)
                })
                .child(said)
        }))
        .children(examples)
        .children(opens.then(|| {
            Button::new(ids::SESSION_OPEN_TERMINAL)
                .label(OPEN_TERMINAL)
                .offered(cx.theme().foreground, cx)
                .on_click(move |_, window, cx| {
                    cockpit.update(cx, |cockpit, cx| cockpit.open_terminal(window, cx));
                })
        }))
        .test_support()
        .into_any_element()
}
