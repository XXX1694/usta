use std::path::PathBuf;

use ade_terminal::{Command, SpawnOptions};
use ade_words as say;
use gpui_kit::component::button::Button;
use gpui_kit::component::dialog::DialogId;
use gpui_kit::component::{ActiveTheme, WindowExt as _, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{
    App, Context, Entity, Focusable as _, Role, SharedString, Subscription, TestSupportExt, Window,
    div,
};

use super::page::check_now;
use crate::cockpit::Cockpit;
use crate::fill;
use crate::ids;
use crate::terminal::palette::palette;
use crate::terminal::{TerminalView, TerminalViewEvent};
use crate::text_size::within;
use crate::theme::layout;
use crate::tokens::{Type, press, radius, size, space};
use crate::widgets::mono;
use crate::words::Words as _;

const TERMINAL_KEY: u64 = 0;

pub(super) struct Errand {
    pub(super) title: String,
    pub(super) line: String,
    pub(super) root: Option<PathBuf>,
}

struct ErrandView {
    cockpit: Entity<Cockpit>,
    line: SharedString,
    went_well: Option<bool>,
    terminal: Entity<TerminalView>,
    dialog: Option<DialogId>,
    _events: Subscription,
}

pub(super) fn run(cockpit: &Entity<Cockpit>, errand: Errand, window: &mut Window, cx: &mut App) {
    let title = SharedString::from(errand.title.clone());
    let view = cx.new(|cx| ErrandView::new(cockpit.clone(), errand, window, cx));
    let shown = view.clone();
    let dialog = window.open_dialog(cx, move |dialog, window, cx| {
        dialog
            .rounded(radius::LG)
            .bg(cx.theme().popover)
            .px(space::S6)
            .py(space::S5)
            .w(within(layout::PALETTE_WIDTH, window))
            .close_button(false)
            .overlay_closable(false)
            .title(div().type_title().child(title.clone()))
            .on_ok(|_, _, _| false)
            .child(shown.clone())
    });
    view.update(cx, |view, cx| {
        view.dialog = Some(dialog);
        view.terminal.focus_handle(cx).focus(window, cx);
    });
}

impl ErrandView {
    fn new(
        cockpit: Entity<Cockpit>,
        errand: Errand,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let shell = cockpit.read(cx).terminals().read(cx).shell().to_owned();
        let command = Command::in_login_shell(shell, errand.line.clone());
        let mut options = SpawnOptions::new(command).with_palette(palette(cx));
        if let Some(folder) = errand.root.or_else(std::env::home_dir) {
            options = options.in_directory(folder);
        }
        let terminal = cx.new(|cx| TerminalView::new(TERMINAL_KEY, options, window, cx));
        Self {
            _events: cx.subscribe(&terminal, |this, _, event, cx| this.hears(event, cx)),
            cockpit,
            line: errand.line.into(),
            went_well: None,
            terminal,
            dialog: None,
        }
    }

    fn hears(&mut self, event: &TerminalViewEvent, cx: &mut Context<Self>) {
        match event {
            TerminalViewEvent::Exited(code) => self.went_well = Some(*code == Some(0)),
            TerminalViewEvent::Failed => self.went_well = Some(false),
            _ => return,
        }
        cx.notify();
    }

    fn close(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(dialog) = self.dialog.take() {
            window.defer(cx, move |window, cx| window.close_dialog_by_id(dialog, cx));
        }
    }
}

impl Render for ErrandView {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let ink = cx.theme().foreground;
        let quiet = cx.theme().muted_foreground;
        let told = match self.went_well {
            None => say::connections::go_on_in_the_terminal(),
            Some(true) => say::connections::it_is_over(),
            Some(false) => say::connections::it_did_not_work(),
        };
        let check = (self.went_well == Some(true)).then(|| {
            Button::new(ids::CONNECTING_CHECK)
                .label(say::connections::check())
                .commit(false, cx)
                .on_click(cx.listener(|this, _, window, cx| {
                    this.cockpit
                        .update(cx, |cockpit, cx| cockpit.errand_is_done(cx));
                    check_now(&this.cockpit.clone(), cx);
                    this.close(window, cx);
                }))
        });
        let close = Button::new(ids::CONNECTING_CLOSE)
            .label(match self.went_well {
                None => say::common::cancel(),
                Some(_) => say::common::close(),
            })
            .word(ink, cx)
            .mr(-press::PAD)
            .on_click(cx.listener(|this, _, window, cx| this.close(window, cx)));
        let state = div()
            .id(ids::CONNECTING_STATE)
            .role(Role::Status)
            .aria_label(told)
            .w_full()
            .type_body()
            .child(told)
            .test_support();
        let screen = div()
            .w_full()
            .h(size::ASKED)
            .rounded(radius::LG)
            .overflow_hidden()
            .bg(fill::inset(cx))
            .child(self.terminal.clone());
        let line = div()
            .flex_1()
            .min_w_0()
            .truncate()
            .child(mono(self.line.clone(), cx).text_color(quiet));
        v_flex()
            .w_full()
            .gap(space::S3)
            .child(state)
            .child(screen)
            .child(
                h_flex()
                    .w_full()
                    .h(size::ROW)
                    .gap(space::S3)
                    .children(check)
                    .child(line)
                    .child(close),
            )
    }
}
