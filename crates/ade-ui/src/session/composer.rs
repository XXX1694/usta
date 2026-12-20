use crate::widgets::Idle as _;
use std::cell::Cell;
use std::rc::Rc;

use ade_core::{AgentKind, TaskSession};
use gpui_kit::assets::IconName;
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::input::{Enter, Escape, IndentInline, MoveDown, MoveUp, Textarea};
use gpui_kit::component::{ActiveTheme, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, App, Context, Div, ExternalPaths, Focusable, FontWeight, MouseButton, Pixels,
    SharedString, TestSupportExt, Window, canvas, div,
};

use super::SessionView;
use super::controls::{Controls, Room};
use super::{effort, goal, slash_list};
use crate::cockpit::SendBlock;
use crate::fill;
use crate::ids;
use crate::status::agent_with_model;
use crate::theme::layout;
use crate::tokens::{Type, glow, radius, size, space, width};
use crate::widgets::lit_primary;

const SEND_HINT: &str = "Send to the agent";
const START_GOAL: &str = "Start goal";
const START_HINT: &str = "Claude Code keeps working until this is done: /goal";
const TOO_LONG: &str = "A goal can be up to 4,000 characters";
const GOAL_MODE: &str = "Goal";
const GOAL_MODE_HINT: &str = "Claude Code works until what you describe is done";
const CANCEL: &str = "Cancel";
const NOT_RUNNING: &str = "The agent is not running";
const NOT_HEARD: &str = "Claude Code has not answered yet: look at the terminal";
const CARD_OPEN: &str = "Answer the card above first";

pub fn room(width: Pixels) -> Room {
    if width >= width::COMPOSER_ROOMY {
        Room::Roomy
    } else if width >= width::COMPOSER_TIGHT {
        Room::Snug
    } else {
        Room::Tight
    }
}

fn measured(cell: Rc<Cell<Pixels>>) -> impl IntoElement {
    canvas(
        move |bounds, window, _| {
            let before = cell.replace(bounds.size.width);
            if room(before) != room(bounds.size.width) {
                window.refresh();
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
    let border = fill::ring(cx);
    let ring = theme.ring;
    let block = view.cockpit.read(cx).send_block(cx);
    let can_send = block.is_none();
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
        room: room(view.composer_width.get()),
    };
    let tools = h_flex()
        .gap(space::S1)
        .min_w_0()
        .overflow_hidden()
        .child(controls.plus(picks_mode, cx))
        .when(picks_mode, |row| {
            row.child(divider(cx))
                .child(controls.mode(modes, mode_locked, view.cockpit.clone(), cx))
                .child(controls.model(cx))
                .child(effort::chip(view, &controls, window, cx))
        });
    let send = if goal_mode {
        lit_primary(
            start_goal()
                .idle_solid(cx, !can_send || written.trim().is_empty() || too_long)
                .tooltip(if too_long { TOO_LONG } else { hint(START_HINT) })
                .on_click(cx.listener(|view, _, window, cx| view.send_goal(window, cx))),
            can_send,
            cx,
        )
    } else {
        lit_primary(
            Button::new(ids::COMPOSER_SEND)
                .primary()
                .icon(IconName::ArrowUp)
                .idle_solid(cx, !can_send)
                .tooltip(hint(SEND_HINT))
                .on_click(cx.listener(|view, _, window, cx| view.send(false, window, cx))),
            can_send,
            cx,
        )
    };
    let frame = shell(focused, goal_mode, cx)
        .id(ids::COMPOSER)
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(|view, _, window, cx| {
                view.composer
                    .update(cx, |composer, cx| composer.focus(window, cx));
            }),
        )
        .drag_over::<ExternalPaths>(move |style, _, _, _| {
            style.border_color(border).shadow(glow(ring))
        })
        .capture_action(cx.listener(|view, _: &MoveUp, _, cx| {
            if view.slash_open(cx) {
                view.slash_move(-1, cx);
                cx.stop_propagation();
            }
        }))
        .capture_action(cx.listener(|view, _: &MoveDown, _, cx| {
            if view.slash_open(cx) {
                view.slash_move(1, cx);
                cx.stop_propagation();
            }
        }))
        .capture_action(cx.listener(|view, enter: &Enter, window, cx| {
            if !enter.shift && view.slash_enter_takes(cx) {
                view.slash_accept(window, cx);
                cx.stop_propagation();
            }
        }))
        .capture_action(cx.listener(|view, _: &IndentInline, window, cx| {
            if view.slash_open(cx) {
                view.slash_accept(window, cx);
                cx.stop_propagation();
            }
        }))
        .capture_action(cx.listener(|view, _: &Escape, window, cx| {
            if view.slash_open(cx) {
                view.slash_close(cx);
                cx.stop_propagation();
            } else if view.goal.mode {
                view.leave_goal_mode(window, cx);
                cx.stop_propagation();
            }
        }))
        .child(measured(view.composer_width.clone()))
        .when(goal_mode, |frame| {
            frame.child(goal_strip(
                goal_cancel()
                    .on_click(cx.listener(|view, _, window, cx| view.leave_goal_mode(window, cx))),
                cx,
            ))
        })
        .child(
            div()
                .w_full()
                .px(space::S1)
                .child(Textarea::new(&view.composer).appearance(false).type_body()),
        )
        .child(
            h_flex()
                .gap(space::S1)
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
                .when(picks_mode, |row| row.child(controls.goal(goal_mode, cx)))
                .child(send),
        )
        .test_support();
    div()
        .relative()
        .w_full()
        .children(slash_list::list(view, cx))
        .child(frame)
        .into_any_element()
}

pub fn shell(focused: bool, goal: bool, cx: &App) -> Div {
    let theme = cx.theme();
    let edge = if goal {
        theme.primary
    } else if focused {
        fill::ring(cx)
    } else {
        theme.border
    };
    v_flex()
        .relative()
        .w_full()
        .px(space::S3)
        .pt(space::S3)
        .pb(space::S2)
        .gap(space::S2)
        .rounded(radius::XL)
        .border_1()
        .border_color(edge)
        .bg(theme.secondary)
        .when(focused || goal, |composer| {
            composer.shadow(glow(theme.ring))
        })
}

pub fn goal_strip(cancel: Button, cx: &App) -> Div {
    let theme = cx.theme();
    h_flex()
        .w_full()
        .px(space::S1)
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

fn divider(cx: &App) -> Div {
    div()
        .flex_none()
        .w(layout::HAIRLINE)
        .h(size::ICON)
        .bg(cx.theme().border)
}
