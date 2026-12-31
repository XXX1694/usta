use ade_core::{AgentKind, TaskSession};
use ade_words as say;
use gpui_kit::assets::IconName;
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::input::Textarea;
use gpui_kit::component::{ActiveTheme, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, App, Context, Div, Focusable, Hsla, KeyUpEvent, MouseButton, Pixels, Role,
    SharedString, TestSupportExt, Window, div,
};

use super::SessionView;
use super::choices::Modes;
use super::controls::{Controls, Room};
use super::{choices, composer_keys, goal, guests, message_acts, notice, shelf, slash_list};
use crate::cockpit::{SendBlock, Wait};
use crate::emblem::emblem;
use crate::motion::entering;
use crate::shortcuts::Dictate;
use crate::status::agent_with_model;
use crate::theme::layout;
use crate::tokens::{Type, press, size, space, width};
use crate::words::Words as _;
use crate::{ids, page, voice};

pub fn room(width: Pixels) -> Room {
    if width >= width::COMPOSER_ROOMY {
        Room::Roomy
    } else if width >= width::COMPOSER_TIGHT {
        Room::Snug
    } else {
        Room::Tight
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Stands {
    Aside,
    Alone,
    Under,
}

pub(super) fn composer(
    view: &mut SessionView,
    session: &TaskSession,
    stands: Stands,
    window: &mut Window,
    cx: &mut Context<SessionView>,
) -> (AnyElement, Option<Hsla>) {
    let focused = view.composer.read(cx).focus_handle(cx).is_focused(window);
    let goal_mode = view.goal.mode;
    let theme = cx.theme().clone();
    let block = view.cockpit.read(cx).send_block(cx);
    let can_send = block.is_none();
    let takes = can_send
        || view
            .cockpit
            .read(cx)
            .waits_for(session.id, cx)
            .is_some_and(Wait::is_firm);
    let can_stop = view.cockpit.read(cx).can_interrupt(session.id, cx);
    let folded = block == Some(SendBlock::CardOpen);
    let leans_in =
        view.leans_in || window.last_input_was_keyboard() || !view.has_nothing_to_say(cx);
    let is_a_guest = session.agent == AgentKind::Acp;
    let hint = |ready: &'static str| match block {
        None => ready,
        Some(SendBlock::NotRunning) if takes => say::session::goes_when_session_runs(),
        Some(SendBlock::NotRunning) => say::session::agent_is_not_running(),
        Some(SendBlock::NotHeard) if is_a_guest => say::guests::goes_when_it_is_ready(),
        Some(SendBlock::NotHeard) => say::session::goes_when_claude_code(),
        Some(SendBlock::CardOpen) => say::composer::answer_above_first(),
        Some(SendBlock::Asks) => say::session::goes_after_you_answer(),
    };
    let picks_mode = session.agent == AgentKind::Claude;
    let modes = view.cockpit.read(cx).offered_modes(session.permission_mode);
    let mode_locked = !view.cockpit.read(cx).can_switch_mode(session.id, cx);
    let too_long = goal_mode && view.message(cx).chars().count() > goal::LIMIT;
    let is_waiting = view.waits_for_a_file();
    let stops_first = view.stops_before_it_sends(cx);
    let is_promised = view.shelf.is_promised(session.id);
    let shelf = shelf::shelf(view, session.id, window, cx);
    let is_landed_on = view.shelf.is_landed_on();
    let is_lit = (focused && (!folded || leans_in)) || is_landed_on;
    let controls = Controls {
        view: cx.entity(),
        session,
        enabled: can_send,
        blocked: hint(""),
    };
    let spot = view.spot(session.id, cx);
    let tools = h_flex()
        .flex_shrink_1()
        .min_w_0()
        .gap(space::S0_5)
        .child(whole(match is_a_guest {
            true => controls.plus_of_the_guest(cx),
            false => controls.plus(picks_mode, cx),
        }))
        .child(voice::mic(&spot, cx))
        .children((is_a_guest && guests::wants_a_word(session)).then(|| guests::may_not_ask(cx)))
        .children(controls.choices_of_the_guest(cx))
        .when(picks_mode, |row| {
            let modes = Modes {
                offered: modes,
                locked: mode_locked,
            };
            let choices = choices::chip(view, &controls, modes, cx);
            row.child(div().flex_shrink_1().min_w_0().child(choices))
        });
    let empty = view.has_nothing_to_say(cx) && !is_waiting;
    let no_words = view.composer.read(cx).value().trim().is_empty();
    let send = if goal_mode {
        start_goal()
            .commit(!can_send || no_words || too_long || is_waiting, cx)
            .tooltip(if too_long {
                say::session::over_the_limit()
            } else {
                hint(say::session::work_until_this_is())
            })
            .on_click(cx.listener(|view, _, window, cx| view.send_goal(window, cx)))
    } else {
        let yields = notice::waits_for_the_terminal(view.cockpit.read(cx), session, cx);
        let when = match (takes, empty) {
            _ if is_waiting && !goal_mode => {
                Some(say::session::sends_when_picture_arrives().into())
            }
            (false, _) => Some(hint("").into()),
            (true, true) => None,
            _ if stops_first && is_a_guest => Some(say::guests::it_stops_first().into()),
            _ if stops_first => Some(say::editing::stops_first().into()),
            (true, false) => later(view, session, can_send, cx),
        };
        Button::new(ids::COMPOSER_SEND)
            .label(match stops_first {
                true => say::editing::stop_and_send(),
                false => say::session::send(),
            })
            .map(|send| match (takes && empty, yields) {
                (true, _) => send.at_rest(cx),
                (false, true) if takes => send.word(theme.foreground, cx),
                (false, _) => send.commit(!takes || is_promised, cx),
            })
            .when_some(when, |send, when: SharedString| send.tooltip(when))
            .on_click(cx.listener(|view, _, window, cx| view.send(false, window, cx)))
    };
    let at_once = (!goal_mode && !stops_first && !is_waiting)
        .then(|| view.message_at_once(session.id, cx))
        .flatten();
    let stops = can_stop && empty && !goal_mode;
    let send = if stops {
        stop_button(cx).on_click(cx.listener(|view, _, _, cx| {
            view.stop_agent(cx);
        }))
    } else {
        send
    };
    let edge = edge_of(is_lit, goal_mode, folded, cx);
    let lit = (is_lit || (goal_mode && !folded)).then_some(edge);
    let frame = match stands {
        Stands::Alone => on_an_island(),
        Stands::Aside | Stands::Under => shell(edge),
    };
    let frame = composer_keys::bound(frame.id(ids::COMPOSER), cx)
        .on_key_down(cx.listener(SessionView::voice_key_down))
        .on_action(cx.listener(|view, _: &Dictate, window, cx| view.dictates(window, cx)))
        .capture_key_up(cx.listener(|view, event: &KeyUpEvent, window, cx| {
            view.enter_let_go(event, window, cx);
        }))
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(SessionView::leans_into_the_box),
        )
        .when(goal_mode, |frame| {
            frame.child(goal_strip(
                goal_cancel().on_click(cx.listener(|view, _, _, cx| view.leave_goal_mode(cx))),
                cx,
            ))
        })
        .children(message_acts::strip(view, cx))
        .children(shelf)
        .child(
            h_flex()
                .items_center()
                .gap(space::S3)
                .child(
                    div().flex_1().min_w_0().ml(-size::FIELD_INSET).child(
                        Textarea::new(&view.composer)
                            .appearance(false)
                            .type_living(),
                    ),
                )
                .children(keys_of_the_answers(view, cx)),
        )
        .children((!folded).then(|| {
            h_flex()
                .ml(-press::PAD)
                .gap(space::S0_5)
                .child(tools)
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .px(space::S1)
                        .children(begins(view, session, can_send, cx)),
                )
                .when(!session.talks_in_the_chat(), |row| {
                    row.child(
                        div()
                            .min_w_0()
                            .truncate()
                            .px(space::S1)
                            .type_meta()
                            .text_color(theme.muted_foreground)
                            .child(SharedString::from(agent_with_model(
                                session.agent,
                                session.model.as_deref(),
                            ))),
                    )
                })
                .children(at_once)
                .child(div().flex_none().pl(space::S1).child(send))
        }))
        .test_support();
    let field = div()
        .relative()
        .w_full()
        .children(slash_list::list(view, cx))
        .children(voice::strip(&spot, cx))
        .child(frame);
    (field.into_any_element(), lit)
}

fn keys_of_the_answers(view: &SessionView, cx: &Context<SessionView>) -> Option<AnyElement> {
    view.arrows_go_to_the_answers(cx).then(|| {
        page::hint(say::composer::arrows_and_enter(), cx)
            .id(ids::COMPOSER_ANSWER_KEYS)
            .flex_none()
            .test_support()
            .into_any_element()
    })
}

fn begins(
    view: &SessionView,
    session: &TaskSession,
    can_send: bool,
    cx: &Context<SessionView>,
) -> Option<AnyElement> {
    let is_new = view.row_count() == 0 && session.talks_in_the_chat();
    let is_written = !view.composer.read(cx).value().trim().is_empty();
    (is_new && is_written && can_send).then(|| {
        let line = page::hint(say::session::enter_starts(), cx)
            .id(ids::COMPOSER_BEGINS)
            .role(Role::Status)
            .aria_label(say::session::enter_starts())
            .truncate()
            .text_right()
            .test_support();
        entering(line, ids::COMPOSER_BEGINS.into(), cx)
    })
}

fn later(
    view: &SessionView,
    session: &TaskSession,
    can_send: bool,
    cx: &Context<SessionView>,
) -> Option<SharedString> {
    if view.comes_back(session.id, cx) {
        return Some(say::session::resumes_session().into());
    }
    let when = view.goes_later(session.id, cx)?;
    Some(match can_send {
        true => say::session::it_goes_or_at_once(when).into(),
        false => say::session::it_goes(when).into(),
    })
}

fn whole(control: AnyElement) -> Div {
    div().flex_none().child(control)
}

pub fn stop_button(cx: &App) -> Button {
    Button::new(ids::COMPOSER_STOP)
        .icon(IconName::Square)
        .offered(cx.theme().foreground, cx)
        .min_w(press::STOP)
        .tooltip(say::session::stop_agent_esc())
}

pub fn edge_of(focused: bool, goal: bool, a_card_waits: bool, cx: &App) -> Hsla {
    let theme = cx.theme();
    match (a_card_waits, focused || goal) {
        (true, _) if focused => theme.ring,
        (true, _) => theme.border,
        (false, true) => theme.ring,
        (false, false) => theme.input,
    }
}

pub fn shell(edge: Hsla) -> Div {
    frame().pt(space::S2).border_t_1().border_color(edge)
}

fn frame() -> Div {
    v_flex().relative().w_full().gap(space::S1)
}

fn on_an_island() -> Div {
    frame().pt(space::S2 + layout::HAIRLINE)
}

pub fn goal_strip(cancel: Button, cx: &App) -> Div {
    let theme = cx.theme();
    h_flex()
        .w_full()
        .gap(space::S2)
        .h(size::ROW_SM)
        .child(emblem(
            ids::COMPOSER_GOAL_SIGN.into(),
            IconName::Target,
            say::session::goal(),
            size::ROW_SM.px(),
            theme.ring,
        ))
        .child(div().flex_1())
        .child(cancel)
}

pub fn start_goal() -> Button {
    Button::new(ids::COMPOSER_SEND).label(say::session::start_goal())
}

pub fn goal_cancel() -> Button {
    Button::new(ids::COMPOSER_GOAL_CANCEL)
        .ghost()
        .label(say::common::cancel())
}
