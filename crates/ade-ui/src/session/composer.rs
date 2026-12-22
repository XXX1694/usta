use crate::widgets::Idle as _;
use std::cell::Cell;
use std::rc::Rc;

use ade_core::{AgentKind, PermissionMode, TaskSession};
use gpui_kit::assets::IconName;
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::input::Textarea;
use gpui_kit::component::{ActiveTheme, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, App, Context, Div, Entity, ExternalPaths, Focusable, FontWeight, MouseButton,
    Pixels, SharedString, TestSupportExt, Window, canvas, div,
};

use super::SessionView;
use super::controls::{Controls, Room};
use super::input::CARD_OPEN;
use super::{composer_keys, effort, goal, slash_list, usage};
use crate::cockpit::SendBlock;
use crate::fill;
use crate::ids;
use crate::motion;
use crate::status::agent_with_model;
use crate::tokens::{Type, press, size, space, width};
use crate::words::Words as _;

const SEND: &str = "Send";
const STOP: &str = "Stop";
const SEND_HINT: &str = "Send to the agent";
const START_GOAL: &str = "Start goal";
const START_HINT: &str = "Claude Code keeps working until this is done: /goal";
const TOO_LONG: &str = "A goal can be up to 4,000 characters";
const GOAL_MODE: &str = "Goal";
const GOAL_MODE_HINT: &str = "Claude Code works until what you describe is done";
const STOP_HINT: &str = "Stop the agent (Esc)";
const CANCEL: &str = "Cancel";
const NOT_RUNNING: &str = "The agent is not running";
const NOT_HEARD: &str = "Claude Code has not answered yet: look at the terminal";

pub fn room(width: Pixels) -> Room {
    if width >= width::COMPOSER_ROOMY {
        Room::Roomy
    } else if width >= width::COMPOSER_TIGHT {
        Room::Snug
    } else {
        Room::Tight
    }
}

fn taken(session: &TaskSession, can_stop: bool) -> Pixels {
    let shortest = PermissionMode::Auto.label().len();
    let longer = session
        .permission_mode
        .label()
        .len()
        .saturating_sub(shortest);
    let mut taken = width::LETTER * longer as f32;
    if can_stop {
        taken += size::ROW_TWO;
    }
    if usage::is_full(session) {
        taken += width::COMPACT;
    }
    taken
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
    let (hovered, track) = motion::hovering(&ids::COMPOSER.into(), window, cx);
    let goal_mode = view.goal.mode;
    let theme = cx.theme().clone();
    let border = fill::ring(cx);
    let block = view.cockpit.read(cx).send_block(cx);
    let can_send = block.is_none();
    let can_stop = view.cockpit.read(cx).can_interrupt(session.id, cx);
    let hint = |ready: &'static str| match block {
        None => ready,
        Some(SendBlock::NotRunning) => NOT_RUNNING,
        Some(SendBlock::NotHeard) => NOT_HEARD,
        Some(SendBlock::CardOpen) => CARD_OPEN,
    };
    let picks_mode = session.agent == AgentKind::Claude;
    let modes = view.cockpit.read(cx).offered_modes(session.permission_mode);
    let mode_locked = !view.cockpit.read(cx).can_switch_mode(session.id);
    let written = view.composer.read(cx).value();
    let too_long = goal_mode && written.chars().count() > goal::LIMIT;
    let controls = Controls {
        view: cx.entity(),
        session,
        enabled: can_send,
        blocked: hint(""),
        room: room(view.composer_width.get() - taken(session, can_stop)),
        near: if focused { 1.0 } else { hovered },
    };
    let shows_goal = controls.room > Room::Tight || !(can_stop || goal_mode);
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
    let ready = can_send && !written.trim().is_empty();
    let send = if goal_mode {
        start_goal()
            .idle_solid(cx, !can_send || written.trim().is_empty() || too_long)
            .tooltip(if too_long { TOO_LONG } else { hint(START_HINT) })
            .on_click(cx.listener(|view, _, window, cx| view.send_goal(window, cx)))
    } else {
        Button::new(ids::COMPOSER_SEND)
            .label(SEND)
            .commit(!ready, cx)
            .tooltip(hint(SEND_HINT))
            .on_click(cx.listener(|view, _, window, cx| view.send(false, window, cx)))
    };
    let frame = composer_keys::bound(shell(focused, goal_mode, cx).id(ids::COMPOSER), cx)
        .on_hover(track)
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(|view, _, window, cx| {
                view.composer
                    .update(cx, |composer, cx| composer.focus(window, cx));
            }),
        )
        .drag_over::<ExternalPaths>(move |style, _, _, _| style.border_color(border))
        .child(measured(view.composer_width.clone(), cx.entity()))
        .when(goal_mode, |frame| {
            frame.child(goal_strip(
                goal_cancel().on_click(cx.listener(|view, _, _, cx| view.leave_goal_mode(cx))),
                cx,
            ))
        })
        .child(
            div()
                .ml(-size::FIELD_INSET)
                .child(Textarea::new(&view.composer).appearance(false).type_prose()),
        )
        .child(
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
                .when(can_stop, |row| {
                    row.child(stop_button(cx).on_click(cx.listener(|view, _, _, cx| {
                        view.stop_agent(cx);
                    })))
                })
                .child(
                    div()
                        .flex_none()
                        .when(!ready, |send| send.mr(-press::PAD))
                        .child(send),
                ),
        )
        .test_support();
    div()
        .relative()
        .w_full()
        .children(slash_list::list(view, cx))
        .child(frame)
        .into_any_element()
}

fn whole(control: AnyElement) -> Div {
    div().flex_none().child(control)
}

pub fn stop_button(cx: &App) -> Button {
    Button::new(ids::COMPOSER_STOP)
        .label(STOP)
        .word(cx.theme().foreground, cx)
        .tooltip(STOP_HINT)
}

pub fn shell(focused: bool, goal: bool, cx: &App) -> Div {
    let theme = cx.theme();
    let edge = if goal || focused {
        theme.primary
    } else {
        theme.input
    };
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
        .text_color(theme.primary)
        .child(crate::widgets::row_icon(IconName::Target).text_color(theme.primary))
        .child(
            div()
                .type_meta()
                .font_weight(FontWeight::MEDIUM)
                .child(GOAL_MODE),
        )
        .child(
            div()
                .flex_1()
                .min_w_0()
                .truncate()
                .type_meta()
                .text_color(theme.muted_foreground)
                .child(GOAL_MODE_HINT),
        )
        .child(cancel)
}

pub fn start_goal() -> Button {
    Button::new(ids::COMPOSER_SEND)
        .primary()
        .icon(IconName::Target)
        .label(START_GOAL)
}

pub fn goal_cancel() -> Button {
    Button::new(ids::COMPOSER_GOAL_CANCEL)
        .ghost()
        .icon(IconName::X)
        .label(CANCEL)
}
