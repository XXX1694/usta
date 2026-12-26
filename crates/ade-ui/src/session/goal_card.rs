use ade_core::{SessionId, TaskSession};
use ade_words as say;
use gpui_kit::assets::IconName;
use gpui_kit::component::button::Button;
use gpui_kit::component::{ActiveTheme, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, Context, Div, SharedString, TestSupportExt, Window, div};

use super::SessionView;
use super::goal::{self, Goal, GoalSignal};
use super::sheet::Sheet;
use crate::emblem::emblem;
use crate::ids;
use crate::motion;
use crate::theme::layout;
use crate::tokens::{Type, press, sheet, space, waits};
use crate::widgets::Idle as _;
use crate::words::Words as _;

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
        self.first_went(session, text, cx);
        match goal::signal(text) {
            Some(GoalSignal::Set(condition)) => {
                let since = motion::now(cx);
                let known = self.cockpit.read(cx).state().session(session);
                let cleared = known.and_then(|known| known.cleared_at);
                let ended = known.and_then(|known| known.goal_end);
                self.goal.active.insert(
                    session,
                    Goal {
                        condition,
                        since,
                        cleared,
                        ended,
                    },
                );
                self.start_goal_clock(cx);
            }
            Some(GoalSignal::Clear) => {
                self.goal.active.remove(&session);
            }
            Some(GoalSignal::Status) | None => {}
        }
        if !self.types_in_a_terminal() {
            self.cockpit.update(cx, |cockpit, cx| {
                cockpit.give_the_panel_back(session, cx);
            });
        }
    }

    fn start_goal_clock(&mut self, cx: &mut Context<Self>) {
        if self.goal.clock.is_some() {
            return;
        }
        self.goal.clock = Some(cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor().timer(waits::GOAL_CLOCK).await;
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
            .is_some_and(|goal| goal.outlived_by(session));
        if !running || outlived {
            self.goal.active.remove(&session.id);
        }
    }

    pub fn toggle_goal_mode(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.goal.mode {
            self.leave_goal_mode(cx);
        } else {
            self.enter_goal_mode(window, cx);
        }
    }

    pub(super) fn enter_goal_mode(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.goal.mode = true;
        if let Some(shown) = self.shown {
            self.shelf.take_the_promise_back(shown);
        }
        self.composer
            .update(cx, |composer, cx| composer.focus(window, cx));
        cx.notify();
    }

    pub(super) fn leave_goal_mode(&mut self, cx: &mut Context<Self>) {
        self.goal.mode = false;
        cx.notify();
    }

    pub fn send_goal(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.message(cx).chars().count() > goal::LIMIT || self.waits_for_a_file() {
            return;
        }
        let words = self.composer.read(cx).value();
        let Some((session, command)) = self.shown.zip(goal::command(&words)) else {
            return;
        };
        let command = self.with_its_files_in_a_line(session, &command, cx);
        if self.submit(&command, cx) {
            self.composer
                .update(cx, |composer, cx| composer.set_value("", window, cx));
            self.clear_the_shelf(session, cx);
            self.leave_goal_mode(cx);
            self.gives_the_draft_back(window, cx);
        }
    }
}

pub(super) fn card(
    view: &SessionView,
    session: &TaskSession,
    enabled: bool,
    sheet: Sheet,
    cx: &Context<SessionView>,
) -> Option<AnyElement> {
    let goal = view.goal.active.get(&session.id)?;
    let spent = goal::elapsed(goal.since, motion::now(cx));
    let status = Button::new(ids::GOAL_STATUS)
        .label(say::session::status())
        .word(cx.theme().muted_foreground, cx)
        .idle(cx, !enabled)
        .tooltip(say::session::how_goal_stands_goal())
        .on_click(cx.listener(|view, _, _, cx| {
            view.run_command(STATUS_COMMAND, cx);
        }));
    let stop = Button::new(ids::GOAL_STOP)
        .label(say::session::stop_goal())
        .word(cx.theme().foreground, cx)
        .idle(cx, !enabled)
        .tooltip(say::session::stop_goal_goal_clear())
        .on_click(cx.listener(|view, _, _, cx| {
            view.run_command(STOP_COMMAND, cx);
        }));
    let (beside, inline) = sheet.placed(sign(cx));
    let back = view.way_before_the_goal(goal, cx);
    let actions = back.into_iter().chain([status, stop]);
    let body = face(&goal.condition, &spent, inline, actions, cx)
        .id(ids::GOAL_CARD)
        .test_support();
    Some(sheet.row(beside, body).pt(space::S3).into_any_element())
}

pub fn sign(cx: &App) -> AnyElement {
    let ink = cx.theme().ring;
    emblem(
        ids::GOAL_SIGN.into(),
        IconName::Target,
        say::session::goal_is_active(),
        sheet::ENTRY.px(),
        ink,
    )
    .into_any_element()
}

pub fn face(
    condition: &str,
    spent: &str,
    sign: Option<AnyElement>,
    actions: impl IntoIterator<Item = Button>,
    cx: &App,
) -> Div {
    let theme = cx.theme();
    v_flex()
        .w_full()
        .child(
            h_flex()
                .w_full()
                .items_start()
                .gap(space::S3)
                .children(sign)
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .type_body()
                        .line_height(sheet::ENTRY)
                        .text_ellipsis()
                        .line_clamp(layout::GOAL_LINES)
                        .child(SharedString::from(condition.to_owned())),
                )
                .child(
                    h_flex()
                        .flex_none()
                        .h(sheet::ENTRY)
                        .mr(-press::PAD)
                        .type_note()
                        .text_color(theme.muted_foreground)
                        .child(SharedString::from(spent.to_owned()))
                        .children(actions),
                ),
        )
        .child(
            div()
                .w_full()
                .mt(space::S3)
                .h(layout::HAIRLINE)
                .bg(theme.border),
        )
}
