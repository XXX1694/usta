use std::time::{Duration, Instant};

use ade_bridge::readiness::Step;
use ade_terminal::{Command, SpawnOptions};
use ade_words as say;
use gpui_kit::component::button::Button;
use gpui_kit::component::dialog::DialogId;
use gpui_kit::component::{ActiveTheme, WindowExt as _, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{
    App, AsyncWindowContext, ClipboardItem, Context, Entity, Focusable as _, Role, SharedString,
    Subscription, Task, TestSupportExt, WeakEntity, Window, div,
};

use super::patience::{A_SECOND, counted, is_counted, is_slow, slow, way_out};
use super::step_words::{checking, title, to_do, under_way, unfinished};
use crate::cockpit::{Cockpit, Watching};
use crate::terminal::palette::palette;
use crate::terminal::{TerminalView, TerminalViewEvent};
use crate::text_size::within;
use crate::theme::layout;
use crate::tokens::motion::LONG_LOOK;
use crate::tokens::{Type, press, radius, size, space, tabular_figures};
use crate::widgets::mono;
use crate::words::Words as _;
use crate::{fill, ids, motion};

const GRACE: Duration = Duration::from_secs(2);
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
    began: Instant,
    is_copied: bool,
    looks_since: Option<Instant>,
    _long_look: Task<()>,
    _ticks: Task<()>,
    terminal: Entity<TerminalView>,
    dialog: Option<DialogId>,
    _watching: Watching,
    _events: Subscription,
    _cockpit: Subscription,
    _leaving: Task<()>,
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
            began: motion::now(cx),
            is_copied: false,
            looks_since: None,
            _long_look: Task::ready(()),
            _ticks: Self::ticks(cx),
            terminal,
            dialog: None,
            _watching: start.watching,
            _leaving: Task::ready(()),
        }
    }

    fn ticks(cx: &mut Context<Self>) -> Task<()> {
        cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor().timer(A_SECOND).await;
                let goes_on = this.update(cx, |step, cx| {
                    let goes_on = step.ended.is_none() && is_counted(step.step);
                    if goes_on {
                        cx.notify();
                    }
                    goes_on
                });
                if !goes_on.unwrap_or_default() {
                    return;
                }
            }
        })
    }

    fn waited(&self, cx: &App) -> Option<Duration> {
        let waits = self.ended.is_none() && !self.done && is_counted(self.step);
        waits.then(|| motion::now(cx).saturating_duration_since(self.began))
    }

    fn copies(&mut self, cx: &mut Context<Self>) {
        cx.write_to_clipboard(ClipboardItem::new_string(self.line.clone()));
        self.is_copied = true;
        cx.notify();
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
        self.began = motion::now(cx);
        self.is_copied = false;
        self._ticks = Self::ticks(cx);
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
            .aria_label(SharedString::from(self.line.clone()))
            .flex_1()
            .min_w_0()
            .truncate()
            .child(mono(SharedString::from(self.line.clone()), cx).text_color(quiet))
            .test_support();
        let waited = self.waited(cx);
        let slow = waited.filter(|spent| is_slow(*spent)).map(|_| {
            let copy = Button::new(ids::STEP_COPY)
                .label(match self.is_copied {
                    true => say::about::details_copied(),
                    false => say::readiness::copy_command(),
                })
                .on_click(cx.listener(|this, _, _, cx| this.copies(cx)));
            motion::entering(slow(copy, cx), ids::STEP_SLOW.into(), cx)
        });
        let count = waited.map(|spent| {
            div()
                .id(ids::STEP_WAITED)
                .flex_none()
                .type_meta()
                .text_color(quiet)
                .font_features(tabular_figures())
                .child(SharedString::from(counted(spent)))
                .test_support()
        });
        let state = div()
            .id(ids::STEP_STATE)
            .role(Role::Status)
            .aria_label(self.state(cx))
            .flex_1()
            .min_w_0()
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
            .child(
                h_flex()
                    .w_full()
                    .items_start()
                    .gap(space::S3)
                    .child(state)
                    .children(count),
            )
            .children(slow)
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
