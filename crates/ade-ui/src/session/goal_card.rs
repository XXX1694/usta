use crate::surface::Card as _;
use crate::widgets::Idle as _;
use ade_core::{SessionId, TaskSession};
use gpui_kit::assets::IconName;
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::{ActiveTheme, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, App, Context, Div, FontWeight, SharedString, TestSupportExt, Window, div,
};

use super::SessionView;
use super::goal::{self, Goal, GoalSignal};
use super::input;
use crate::ids;
use crate::motion;
use crate::theme::layout;
use crate::tokens::{Type, space};
use crate::widgets::row_icon;

const TITLE: &str = "Goal";
const ACTIVE: &str = "Active";
const STATUS: &str = "Status";
const STATUS_HINT: &str = "Ask Claude Code how the goal stands: /goal";
const STOP: &str = "Stop";
const STOP_HINT: &str = "Stop working toward the goal: /goal clear";
const STOP_COMMAND: &str = "/goal clear";
const STATUS_COMMAND: &str = "/goal";

impl SessionView {
    pub fn shown_goal(&self) -> Option<&Goal> {
        self.goal.active.get(&self.shown?)
    }

    pub fn goal_mode(&self) -> bool {
        self.goal.mode
    }

    pub(super) fn note_sent(&mut self, session: SessionId, text: &str, cx: &mut Context<Self>) {
        match goal::signal(text) {
            Some(GoalSignal::Set(condition)) => {
                let since = motion::now(cx);
                let cleared = self
                    .cockpit
                    .read(cx)
                    .state()
                    .session(session)
                    .and_then(|session| session.cleared_at);
                self.goal.active.insert(
                    session,
                    Goal {
                        condition,
                        since,
                        cleared,
                    },
                );
                self.start_goal_clock(cx);
            }
            Some(GoalSignal::Clear) => {
                self.goal.active.remove(&session);
            }
            Some(GoalSignal::Status) | None => {}
        }
    }

    fn start_goal_clock(&mut self, cx: &mut Context<Self>) {
        if self.goal.clock.is_some() {
            return;
        }
        self.goal.clock = Some(cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor().timer(goal::CLOCK).await;
                let going = this
                    .update(cx, |view, cx| {
                        cx.notify();
                        let going = !view.goal.active.is_empty();
                        if !going {
                            view.goal.clock = None;
                        }
                        going
                    })
                    .unwrap_or(false);
                if !going {
                    break;
                }
            }
        }));
    }

    pub(super) fn forget_goal_if_gone(&mut self, session: &TaskSession, running: bool) {
        let outlived = self
            .goal
            .active
            .get(&session.id)
            .is_some_and(|goal| goal.outlived_by(session.cleared_at));
        if !running || outlived {
            self.goal.active.remove(&session.id);
        }
    }

    pub fn toggle_goal_mode(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.goal.mode {
            self.leave_goal_mode(window, cx);
        } else {
            self.enter_goal_mode(window, cx);
        }
    }

    pub(super) fn enter_goal_mode(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.goal.mode = true;
        self.refresh_placeholder(window, cx);
        self.composer
            .update(cx, |composer, cx| composer.focus(window, cx));
        cx.notify();
    }

    pub(super) fn leave_goal_mode(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.goal.mode = false;
        self.refresh_placeholder(window, cx);
        cx.notify();
    }

    pub fn send_goal(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let written = self.composer.read(cx).value().to_string();
        if written.chars().count() > goal::LIMIT {
            return;
        }
        let Some(command) = goal::command(&written) else {
            return;
        };
        if self.submit(&command, cx) {
            self.composer
                .update(cx, |composer, cx| composer.set_value("", window, cx));
            self.leave_goal_mode(window, cx);
        }
    }

    pub(super) fn refresh_placeholder(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let text = input::placeholder(self.placeholder_for, self.goal.mode);
        self.composer.update(cx, |composer, cx| {
            composer.set_placeholder(text, window, cx)
        });
    }
}

pub(super) fn card(
    view: &SessionView,
    session: &TaskSession,
    enabled: bool,
    cx: &Context<SessionView>,
) -> Option<AnyElement> {
    let goal = view.goal.active.get(&session.id)?;
    let spent = goal::elapsed(goal.since, motion::now(cx));
    let status = Button::new(ids::GOAL_STATUS)
        .ghost()
        .icon(IconName::Info)
        .label(STATUS)
        .idle(cx, !enabled)
        .tooltip(STATUS_HINT)
        .on_click(cx.listener(|view, _, _, cx| {
            view.run_command(STATUS_COMMAND, cx);
        }));
    let stop = Button::new(ids::GOAL_STOP)
        .outline()
        .icon(IconName::CircleX)
        .label(STOP)
        .idle(cx, !enabled)
        .tooltip(STOP_HINT)
        .on_click(cx.listener(|view, _, _, cx| {
            view.run_command(STOP_COMMAND, cx);
        }));
    Some(
        face(&goal.condition, &spent, [status, stop], cx)
            .mt(space::S3)
            .id(ids::GOAL_CARD)
            .test_support()
            .into_any_element(),
    )
}

pub fn face(condition: &str, spent: &str, actions: [Button; 2], cx: &App) -> Div {
    let theme = cx.theme();
    v_flex()
        .w_full()
        .gap(space::CARD_GAP)
        .relative()
        .card(cx)
        .child(
            h_flex()
                .gap(space::S2)
                .child(row_icon(IconName::Target).text_color(theme.primary))
                .child(
                    div()
                        .type_body()
                        .font_weight(FontWeight::MEDIUM)
                        .child(TITLE),
                )
                .child(
                    h_flex()
                        .gap(space::S1)
                        .type_meta()
                        .text_color(theme.muted_foreground)
                        .child("·")
                        .child(div().text_color(theme.primary).child(ACTIVE))
                        .child(SharedString::from(format!("· {spent}"))),
                )
                .child(div().flex_1())
                .children(actions),
        )
        .child(
            div()
                .type_body()
                .line_clamp(layout::GOAL_LINES)
                .child(SharedString::from(condition.to_owned())),
        )
}
