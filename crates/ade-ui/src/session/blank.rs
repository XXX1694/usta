use std::cell::Cell;
use std::rc::Rc;

use ade_core::{AgentKind, SessionId, TaskSession};
use ade_words as say;
use gpui_kit::component::button::Button;
use gpui_kit::component::{ActiveTheme, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, Context, Pixels, SharedString, TestSupportExt, Window, div};

use super::SessionView;
use super::guests::wants_a_word;
use super::notice::waits_for_the_terminal;
use super::sheet::measured;
use crate::cockpit::{Cockpit, nothing_was_said};
use crate::first_tasks::{self, Look};
use crate::hints::Stirred;
use crate::ids;
use crate::saved;
use crate::status::name_of;
use crate::theme::layout;
use crate::tokens::{Type, face, size, space, welcome, width};
use crate::words::Words as _;

const EXAMPLES: f32 = 3.;

pub(super) struct Blank {
    room: Rc<Cell<Pixels>>,
    question: Rc<Cell<Pixels>>,
    measured_at: Cell<Pixels>,
    stirred: Stirred<SessionId>,
}

impl Default for Blank {
    fn default() -> Self {
        Self {
            room: Rc::new(Cell::new(layout::WINDOW_HEIGHT)),
            question: Rc::default(),
            measured_at: Cell::default(),
            stirred: Stirred::default(),
        }
    }
}

fn asks_what_to_do(session: &TaskSession) -> SharedString {
    match session.agent {
        AgentKind::Acp => say::guests::what_should_it_do(name_of(session)).into(),
        _ => say::session::what_should_claude_do().into(),
    }
}

fn state(cockpit: &Cockpit, session: &TaskSession, cx: &App) -> (Option<&'static str>, bool) {
    let runs = cockpit.has_agent(session.id, cx);
    if !session.talks_in_the_chat() || !runs && session.is_active() {
        return (Some(say::session::runs_in_terminal()), true);
    }
    if runs {
        let is_untouched = cockpit.queued_for(session.id) == 0;
        return (
            is_untouched.then_some(say::session::what_should_claude_do()),
            false,
        );
    }
    let is_told_below = session.trouble.is_some() || nothing_was_said(session);
    (
        (!is_told_below).then_some(say::session::no_messages()),
        false,
    )
}

fn place_of_the_question(window: Pixels) -> Pixels {
    let example = size::ROW_LG;
    let usual = size::QUESTION_LINE + space::S5 + example * EXAMPLES;
    let free = window - size::HEAD - size::island_head() - welcome::FOOT_WITH_A_NOTICE - usual;
    (free / 2.).max(space::S6)
}

impl SessionView {
    fn saved_or_examples(&self, session: &TaskSession, look: Look, cx: &App) -> Option<AnyElement> {
        let (cockpit, id) = (self.cockpit.clone(), session.id);
        let picks = move |text: &str, _: &mut Window, cx: &mut App| {
            cockpit.update(cx, |cockpit, cx| {
                cockpit.offer_draft(id, text.to_owned(), cx)
            });
        };
        saved::offered(session.project_id, picks, cx)
            .or_else(|| first_tasks::examples(&self.cockpit, session, look, cx))
    }
}

fn may_run_unasked(cx: &App) -> AnyElement {
    div()
        .id(ids::SESSION_MAY_RUN_UNASKED)
        .w_full()
        .type_meta()
        .text_color(cx.theme().muted_foreground)
        .child(say::guests::may_run_without_asking())
        .test_support()
        .into_any_element()
}

fn first_question(
    view: &SessionView,
    session: &TaskSession,
    window: &Window,
    cx: &Context<SessionView>,
) -> AnyElement {
    let Blank {
        room,
        question,
        measured_at,
        stirred,
    } = &view.blank;
    let wide = view.room.get();
    if measured_at.replace(wide) != wide {
        question.set(Pixels::ZERO);
    }
    let top = place_of_the_question(window.viewport_size().height);
    let fits = room.get() >= top + question.get();
    let sheet = view.sheet();
    let look = Look {
        is_roomy: wide >= width::COMPOSER_ROOMY,
        steps_back: waits_for_the_terminal(view.cockpit.read(cx), session, cx),
        lights_up: stirred.since(session.id),
    };
    let asked = fits.then(|| {
        v_flex()
            .relative()
            .w_full()
            .gap(space::S5)
            .child(measured(question.clone(), |at| at.size.height, cx.entity()))
            .child(
                v_flex()
                    .w_full()
                    .gap(space::S3)
                    .child(
                        div()
                            .id(ids::SESSION_QUESTION)
                            .w_full()
                            .map(|asked| match look.is_roomy {
                                true => asked.type_opening(),
                                false => asked.type_opening().text_size(face::OPENING),
                            })
                            .text_color(look.ink(cx.theme().foreground, cx))
                            .child(asks_what_to_do(session))
                            .test_support(),
                    )
                    .children(wants_a_word(session).then(|| may_run_unasked(cx))),
            )
            .children(view.saved_or_examples(session, look, cx))
    });
    div()
        .id(ids::SESSION_BLANK)
        .relative()
        .w_full()
        .flex_1()
        .min_h_0()
        .overflow_hidden()
        .child(measured(room.clone(), |at| at.size.height, cx.entity()))
        .child(stirred.watch(session.id, cx.entity()))
        .children(asked.map(|asked| {
            div()
                .absolute()
                .top(top)
                .left_0()
                .right_0()
                .child(sheet.row(None, asked))
        }))
        .test_support()
        .into_any_element()
}

pub(super) fn blank(
    view: &SessionView,
    session: &TaskSession,
    window: &Window,
    cx: &Context<SessionView>,
) -> AnyElement {
    let (sentence, opens) = state(view.cockpit.read(cx), session, cx);
    if sentence == Some(say::session::what_should_claude_do()) {
        return first_question(view, session, window, cx);
    }
    let cockpit = view.cockpit.clone();
    v_flex()
        .id(ids::SESSION_BLANK)
        .flex_1()
        .min_h_0()
        .items_center()
        .justify_center()
        .gap(space::S3)
        .type_prose()
        .text_color(cx.theme().muted_foreground)
        .children(sentence.map(|said| div().max_w(width::SAMPLE).text_center().child(said)))
        .children(opens.then(|| {
            Button::new(ids::SESSION_OPEN_TERMINAL)
                .label(say::session::open_terminal())
                .offered(cx.theme().foreground, cx)
                .on_click(move |_, window, cx| {
                    cockpit.update(cx, |cockpit, cx| cockpit.open_terminal(window, cx));
                })
        }))
        .test_support()
        .into_any_element()
}
