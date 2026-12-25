use std::time::{Duration, Instant};

use ade_bridge::readiness::Step;
use ade_terminal::{Command, SpawnOptions};
use ade_words as say;
use gpui_kit::component::button::Button;
use gpui_kit::component::dialog::DialogId;
use gpui_kit::component::{ActiveTheme, WindowExt as _, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{
    App, AsyncWindowContext, Context, Entity, Focusable as _, Role, SharedString, Subscription,
    Task, TestSupportExt, WeakEntity, Window, div,
};

use crate::cockpit::{Cockpit, Watching};
use crate::terminal::palette::palette;
use crate::terminal::{TerminalView, TerminalViewEvent};
use crate::text_size::within;
use crate::theme::layout;
use crate::tokens::{Type, press, radius, size, space};
use crate::widgets::mono;
use crate::words::Words as _;
use crate::{fill, ids, motion};

const GRACE: Duration = Duration::from_secs(2);
const LONG_LOOK: Duration = Duration::from_secs(4);
const TERMINAL_KEY: u64 = 0;

pub(crate) struct Start {
    pub step: Step,
    pub line: String,
    pub done: bool,
    pub shell: String,
    pub watching: Watching,
}

pub(crate) struct StepView {
    cockpit: Entity<Cockpit>,
    step: Step,
    line: String,
    shell: String,
    was_done: bool,
    ended: Option<Option<i32>>,
    done: bool,
    gone: bool,
    looks_since: Option<Instant>,
    _long_look: Task<()>,
    terminal: Entity<TerminalView>,
    dialog: Option<DialogId>,
    _watching: Watching,
    _events: Subscription,
    _cockpit: Subscription,
    _leaving: Task<()>,
}

fn title(step: Step) -> &'static str {
    match step {
        Step::Install => say::readiness::install_claude_code(),
        Step::Update => say::readiness::update_claude_code(),
        Step::SignIn | Step::SignInToConsole => say::readiness::sign_in_to_claude(),
    }
}

fn to_do(step: Step) -> &'static str {
    match step {
        Step::Install | Step::Update => title(step),
        Step::SignIn | Step::SignInToConsole => say::readiness::go_on_in_your(),
    }
}

fn under_way(step: Step) -> &'static str {
    match step {
        Step::Install | Step::Update => say::readiness::it_shows_no_progress(),
        Step::SignIn | Step::SignInToConsole => say::readiness::sign_in_to_claude_there(),
    }
}

fn checking(step: Step) -> &'static str {
    match step {
        Step::Install => say::readiness::checking_that_it_starts_dots(),
        Step::Update => say::readiness::checking_new_version_dots(),
        Step::SignIn | Step::SignInToConsole => {
            say::readiness::checking_that_you_are_signed_in_dots()
        }
    }
}

fn unfinished(step: Step) -> &'static str {
    match step {
        Step::Install => say::readiness::claude_code_is_not(),
        Step::Update => say::readiness::claude_code_was_not(),
        Step::SignIn | Step::SignInToConsole => say::readiness::you_are_not_signed(),
    }
}

fn way_out(has_ended: bool, is_done: bool, looks_for: Option<Duration>) -> Option<&'static str> {
    match looks_for {
        _ if is_done => None,
        _ if !has_ended => Some(say::common::cancel()),
        Some(spent) if spent < LONG_LOOK => None,
        _ => Some(say::common::close()),
    }
}

fn named(headline: &'static str) -> impl IntoElement {
    div()
        .id(ids::STEP_TITLE)
        .role(Role::Heading)
        .aria_label(headline)
        .type_title()
        .child(headline)
        .test_support()
}

pub(crate) fn open(
    cockpit: &Entity<Cockpit>,
    start: Start,
    window: &mut Window,
    cx: &mut App,
) -> Entity<StepView> {
    let view = cx.new(|cx| StepView::new(cockpit.clone(), start, window, cx));
    let (shown, escaped) = (view.clone(), view.downgrade());
    let dialog = window.open_dialog(cx, move |dialog, window, cx| {
        dialog
            .rounded(radius::LG)
            .bg(cx.theme().popover)
            .px(space::S6)
            .py(space::S5)
            .w(within(layout::PALETTE_WIDTH, window))
            .close_button(false)
            .overlay_closable(false)
            .title(named(shown.read(cx).headline()))
            .on_ok(|_, _, _| false)
            .on_cancel({
                let escaped = escaped.clone();
                move |_, _, cx| {
                    escaped.update(cx, |step, _| step.gone = true).ok();
                    true
                }
            })
            .child(shown.clone())
    });
    view.update(cx, |view, cx| {
        view.dialog = Some(dialog);
        view.come_forward(window, cx);
    });
    view
}

fn terminal(shell: &str, line: &str, window: &mut Window, cx: &mut App) -> Entity<TerminalView> {
    let command = Command::in_login_shell(shell, line);
    let mut options = SpawnOptions::new(command).with_palette(palette(cx));
    if let Some(home) = std::env::home_dir() {
        options = options.in_directory(home);
    }
    cx.new(|cx| TerminalView::new(TERMINAL_KEY, options, window, cx))
}

impl StepView {
    fn new(
        cockpit: Entity<Cockpit>,
        start: Start,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let terminal = terminal(&start.shell, &start.line, window, cx);
        Self {
            _events: cx.subscribe_in(&terminal, window, Self::on_terminal),
            _cockpit: cx.observe_in(&cockpit, window, |this, _, window, cx| {
                this.follow(window, cx);
            }),
            cockpit,
            step: start.step,
            line: start.line,
            shell: start.shell,
            was_done: start.done,
            ended: None,
            done: false,
            gone: false,
            looks_since: None,
            _long_look: Task::ready(()),
            terminal,
            dialog: None,
            _watching: start.watching,
            _leaving: Task::ready(()),
        }
    }

    pub(crate) fn come_forward(&self, window: &mut Window, cx: &mut App) {
        self.terminal.focus_handle(cx).focus(window, cx);
    }

    pub(crate) fn is_gone(&self) -> bool {
        self.gone
    }

    pub(crate) fn screen(&self, cx: &App) -> Option<String> {
        self.terminal.read(cx).screen_text()
    }

    fn on_terminal(
        &mut self,
        _: &Entity<TerminalView>,
        event: &TerminalViewEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let code = match *event {
            TerminalViewEvent::Exited(code) => code,
            TerminalViewEvent::Failed => None,
            TerminalViewEvent::Started
            | TerminalViewEvent::Found
            | TerminalViewEvent::Printed
            | TerminalViewEvent::Moved
            | TerminalViewEvent::NotTyped(_)
            | TerminalViewEvent::Typed
            | TerminalViewEvent::TitleChanged => return,
        };
        self.ended = Some(code);
        self.cockpit
            .update(cx, |cockpit, cx| cockpit.check_readiness(cx));
        self.follow(window, cx);
    }

    fn time_the_look(&mut self, cx: &mut Context<Self>) {
        if !self.is_checking(cx) {
            self.looks_since = None;
        } else if self.looks_since.is_none() {
            self.looks_since = Some(motion::now(cx));
            self._long_look = cx.spawn(async move |this, cx| {
                cx.background_executor().timer(LONG_LOOK).await;
                this.update(cx, |_, cx| cx.notify()).ok();
            });
        }
    }

    fn follow(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.time_the_look(cx);
        let done = self.step.is_done(self.cockpit.read(cx).readiness());
        let confirmed = !self.was_done || self.ended == Some(Some(0));
        if done && confirmed && !self.done {
            self.done = true;
            let step = self.step;
            self.cockpit
                .update(cx, |cockpit, _| cockpit.step_is_done(step));
            let grace = match self.ended {
                Some(_) => Duration::ZERO,
                None => GRACE,
            };
            self._leaving = cx.spawn_in(window, async move |this, cx| {
                cx.background_executor().timer(grace).await;
                Self::leave(&this, cx);
            });
        }
        cx.notify();
    }

    fn leave(this: &WeakEntity<Self>, cx: &mut AsyncWindowContext) {
        let left = this.update(cx, |this, _| {
            this.gone = true;
            (this.dialog, this.cockpit.clone())
        });
        let Ok((Some(dialog), cockpit)) = left else {
            return;
        };
        cx.update(|window, cx| {
            window.close_dialog_by_id(dialog, cx);
            cockpit.update(cx, |_, cx| cx.notify());
        })
        .ok();
    }

    fn close(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.gone = true;
        if let Some(dialog) = self.dialog {
            window.defer(cx, move |window, cx| window.close_dialog_by_id(dialog, cx));
        }
    }

    fn again(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.ended = None;
        self.terminal = terminal(&self.shell, &self.line, window, cx);
        self._events = cx.subscribe_in(&self.terminal, window, Self::on_terminal);
        self.come_forward(window, cx);
        cx.notify();
    }

    fn is_checking(&self, cx: &App) -> bool {
        self.ended.is_some() && !self.done && self.cockpit.read(cx).is_checking_readiness()
    }

    fn headline(&self) -> &'static str {
        match self.ended {
            None if !self.done => to_do(self.step),
            _ => title(self.step),
        }
    }

    fn state(&self, cx: &App) -> &'static str {
        match self.ended {
            _ if self.done => say::readiness::done(),
            None => under_way(self.step),
            Some(_) if self.is_checking(cx) => checking(self.step),
            Some(_) => unfinished(self.step),
        }
    }
}

impl Render for StepView {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let quiet = cx.theme().muted_foreground;
        let checks = self.is_checking(cx);
        let stopped = self.ended.is_some() && !self.done && !checks;
        let command = div()
            .id(ids::STEP_COMMAND)
            .flex_1()
            .min_w_0()
            .truncate()
            .child(mono(SharedString::from(self.line.clone()), cx).text_color(quiet))
            .test_support();
        let state = div()
            .id(ids::STEP_STATE)
            .role(Role::Status)
            .aria_label(self.state(cx))
            .w_full()
            .type_body()
            .child(self.state(cx))
            .test_support();
        let again = stopped.then(|| {
            Button::new(ids::STEP_AGAIN)
                .label(say::common::try_again())
                .commit(false, cx)
                .on_click(cx.listener(|this, _, window, cx| this.again(window, cx)))
        });
        let looks_for = checks.then(|| {
            let now = motion::now(cx);
            self.looks_since
                .map_or(Duration::ZERO, |since| now.saturating_duration_since(since))
        });
        let cancel = way_out(self.ended.is_some(), self.done, looks_for).map(|label| {
            Button::new(ids::STEP_CANCEL)
                .label(label)
                .word(cx.theme().foreground, cx)
                .mr(-press::PAD)
                .on_click(cx.listener(|this, _, window, cx| this.close(window, cx)))
        });
        v_flex()
            .id(ids::STEP)
            .role(Role::Group)
            .aria_label(title(self.step))
            .w_full()
            .gap(space::S3)
            .child(state)
            .child(
                div()
                    .id(ids::STEP_TERMINAL)
                    .w_full()
                    .h(size::ASKED)
                    .rounded(radius::LG)
                    .overflow_hidden()
                    .bg(fill::inset(cx))
                    .child(self.terminal.clone())
                    .test_support(),
            )
            .child(
                h_flex()
                    .w_full()
                    .h(size::ROW)
                    .gap(space::S3)
                    .children(again)
                    .child(command)
                    .children(cancel),
            )
            .test_support()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_short_look_has_no_way_out_and_a_long_one_can_be_closed() {
        let long = LONG_LOOK + Duration::from_secs(1);
        assert_eq!(way_out(false, false, None), Some("Cancel"));
        assert_eq!(way_out(true, false, Some(Duration::ZERO)), None);
        assert_eq!(way_out(true, false, Some(long)), Some("Close"));
        assert_eq!(way_out(true, false, None), Some("Close"));
        assert_eq!(way_out(true, true, None), None);
    }
}
