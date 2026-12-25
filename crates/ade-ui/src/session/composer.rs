use std::cell::Cell;
use std::rc::Rc;

use ade_core::{AgentKind, PermissionMode, TaskSession};
use ade_words as say;
use gpui_kit::assets::IconName;
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::input::Textarea;
use gpui_kit::component::{ActiveTheme, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, App, Context, Div, Entity, Focusable, Hsla, MouseButton, Pixels, SharedString,
    TestSupportExt, Window, canvas, div,
};

use super::SessionView;
use super::controls::{Controls, Room};
use super::{composer_keys, effort, goal, notice, shelf, slash_list, usage};
use crate::cockpit::{SendBlock, Wait};
use crate::emblem::emblem;
use crate::ids;
use crate::status::agent_with_model;
use crate::tokens::{Type, press, size, space, width};
use crate::words::Words as _;

const SEND: &str = "Send";
const RESUMES: &str = "Resumes the session";
const AT_ONCE: &str = "⌘Enter sends it at once";
const START_GOAL: &str = "Start goal";
const START_HINT: &str = "Work until this is done: /goal";
const TOO_LONG: &str = "Over 4,000 characters";
const GOAL_MODE: &str = "Goal";
const STOP_HINT: &str = "Stop agent (Esc)";
const CANCEL: &str = "Cancel";
const NOT_RUNNING: &str = "The agent is not running";
const GOES_LATER: &str = "Goes when Claude Code is ready";
const GOES_AFTER: &str = "Goes when the session runs again";
const FILE_COMES: &str = "Sends when the picture arrives";
const GOES_AFTER_ANSWER: &str = "Goes after you answer in the terminal";

pub fn room(width: Pixels) -> Room {
    if width >= width::COMPOSER_ROOMY {
        Room::Roomy
    } else if width >= width::COMPOSER_TIGHT {
        Room::Snug
    } else {
        Room::Tight
    }
}

fn taken(session: &TaskSession) -> Pixels {
    let shortest = PermissionMode::Auto.label().len();
    let longer = session
        .permission_mode
        .label()
        .len()
        .saturating_sub(shortest);
    width::LETTER * longer as f32 + press::SIGNS.px()
}

fn room_for(session: &TaskSession, width: Pixels) -> Room {
    let left = width - taken(session);
    match usage::is_full(session) {
        _ if left < width::COMPOSER_LEAST => Room::Least,
        true => room(left - width::COMPACT),
        false => room(left),
    }
}

fn measured(cell: Rc<Cell<Pixels>>, view: Entity<SessionView>) -> impl IntoElement {
    canvas(
        move |bounds, window, cx| {
            if cell.replace(bounds.size.width) != bounds.size.width {
                window.defer(cx, move |_, cx| view.update(cx, |_, cx| cx.notify()));
            }
        },
        |_, _, _, _| {},
    )
    .absolute()
    .inset_0()
}

pub(super) fn composer(
    view: &mut SessionView,
    session: &TaskSession,
    window: &mut Window,
    cx: &mut Context<SessionView>,
) -> AnyElement {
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
    let hint = |ready: &'static str| match block {
        None => ready,
        Some(SendBlock::NotRunning) if takes => GOES_AFTER,
        Some(SendBlock::NotRunning) => NOT_RUNNING,
        Some(SendBlock::NotHeard) => GOES_LATER,
        Some(SendBlock::CardOpen) => say::composer::answer_above_first(),
        Some(SendBlock::Asks) => GOES_AFTER_ANSWER,
    };
    let picks_mode = session.agent == AgentKind::Claude;
    let modes = view.cockpit.read(cx).offered_modes(session.permission_mode);
    let mode_locked = !view.cockpit.read(cx).can_switch_mode(session.id, cx);
    let too_long = goal_mode && view.message(cx).chars().count() > goal::LIMIT;
    let is_waiting = view.waits_for_a_file();
    let is_promised = view.shelf.is_promised(session.id);
    let shelf = shelf::shelf(view, session.id, window, cx);
    let is_landed_on = view.shelf.is_landed_on();
    let is_lit = (focused && (!folded || leans_in)) || is_landed_on;
    let controls = Controls {
        view: cx.entity(),
        session,
        enabled: can_send,
        blocked: hint(""),
        room: room_for(session, view.composer_width.get()),
    };
    let shows_goal = controls.room > Room::Tight || goal_mode;
    let tools = h_flex()
        .flex_shrink_1()
        .min_w_0()
        .gap(space::S0_5)
        .child(whole(controls.plus(picks_mode, cx)))
        .when(picks_mode, |row| {
            let mode = controls.mode(modes, mode_locked, view.cockpit.clone(), cx);
            row.child(div().flex_shrink_1().min_w_0().child(mode))
                .child(whole(controls.model(cx)))
                .child(whole(effort::chip(view, &controls, cx)))
        });
    let empty = view.has_nothing_to_say(cx) && !is_waiting;
    let no_words = view.composer.read(cx).value().trim().is_empty();
    let send = if goal_mode {
        start_goal()
            .commit(!can_send || no_words || too_long || is_waiting, cx)
            .tooltip(if too_long { TOO_LONG } else { hint(START_HINT) })
            .on_click(cx.listener(|view, _, window, cx| view.send_goal(window, cx)))
    } else {
        let yields = notice::waits_for_the_terminal(view.cockpit.read(cx), session, cx);
        let when = match (takes, empty) {
            _ if is_waiting && !goal_mode => Some(FILE_COMES.into()),
            (false, _) => Some(hint("").into()),
            (true, true) => None,
            (true, false) => later(view, session, can_send, cx),
        };
        Button::new(ids::COMPOSER_SEND)
            .label(SEND)
            .map(|send| match (takes && empty, yields) {
                (true, _) => send.at_rest(cx),
                (false, true) if takes => send.word(theme.foreground, cx),
                (false, _) => send.commit(!takes || is_promised, cx),
            })
            .when_some(when, |send, when: SharedString| send.tooltip(when))
            .on_click(cx.listener(|view, _, window, cx| view.send(false, window, cx)))
    };
    let stops = can_stop && empty && !goal_mode;
    let send = if stops {
        stop_button(cx).on_click(cx.listener(|view, _, _, cx| {
            view.stop_agent(cx);
        }))
    } else {
        send
    };
    let frame = composer_keys::bound(
        shell(edge_of(is_lit, goal_mode, folded, cx)).id(ids::COMPOSER),
        cx,
    )
    .capture_key_up(cx.listener(SessionView::enter_let_go))
    .on_mouse_down(
        MouseButton::Left,
        cx.listener(|view, _, window, cx| {
            view.leans_in = true;
            cx.notify();
            view.composer
                .update(cx, |composer, cx| composer.focus(window, cx));
        }),
    )
    .child(measured(view.composer_width.clone(), cx.entity()))
    .when(goal_mode, |frame| {
        frame.child(goal_strip(
            goal_cancel().on_click(cx.listener(|view, _, _, cx| view.leave_goal_mode(cx))),
            cx,
        ))
    })
    .children(shelf)
    .child(
        div().ml(-size::FIELD_INSET).child(
            Textarea::new(&view.composer)
                .appearance(false)
                .type_living(),
        ),
    )
    .children((!folded).then(|| {
        h_flex()
            .ml(-press::PAD)
            .gap(space::S0_5)
            .child(tools)
            .child(div().flex_1())
            .when(!picks_mode, |row| {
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
            .children(usage::context(session, can_send, controls.room, cx))
            .when(picks_mode && shows_goal, |row| {
                row.child(controls.goal(goal_mode, cx))
            })
            .child(div().flex_none().pl(space::S1).child(send))
    }))
    .test_support();
    div()
        .relative()
        .w_full()
        .children(slash_list::list(view, cx))
        .child(frame)
        .into_any_element()
}

fn later(
    view: &SessionView,
    session: &TaskSession,
    can_send: bool,
    cx: &Context<SessionView>,
) -> Option<SharedString> {
    if view.comes_back(session.id, cx) {
        return Some(RESUMES.into());
    }
    let when = view.goes_later(session.id, cx)?;
    Some(match can_send {
        true => format!("It {when}. {AT_ONCE}").into(),
        false => format!("It {when}").into(),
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
        .tooltip(STOP_HINT)
}

pub fn edge_of(focused: bool, goal: bool, a_card_waits: bool, cx: &App) -> Hsla {
    let theme = cx.theme();
    match (a_card_waits, focused || goal) {
        (true, _) if focused => theme.foreground,
        (true, _) => theme.border,
        (false, true) => theme.ring,
        (false, false) => theme.input,
    }
}

pub fn shell(edge: Hsla) -> Div {
    v_flex()
        .relative()
        .w_full()
        .pt(space::S2)
        .gap(space::S1)
        .border_t_1()
        .border_color(edge)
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
            GOAL_MODE,
            size::ROW_SM.px(),
            theme.ring,
        ))
        .child(div().flex_1())
        .child(cancel)
}

pub fn start_goal() -> Button {
    Button::new(ids::COMPOSER_SEND).label(START_GOAL)
}

pub fn goal_cancel() -> Button {
    Button::new(ids::COMPOSER_GOAL_CANCEL).ghost().label(CANCEL)
}
