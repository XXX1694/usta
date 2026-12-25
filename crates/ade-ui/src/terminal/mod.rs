mod again;
mod choice;
mod ime;
mod keys;
mod mouse;
mod paint;
pub mod palette;
mod taken;
mod told;

use std::cell::Cell;
use std::rc::Rc;

use ade_core::time;
use ade_terminal::input::{Key, MouseButton as Reported};
use ade_terminal::{GridSize, Scroll, Snapshot, SpawnOptions, Terminal, TerminalEvent};
use chrono::{DateTime, Utc};
use gpui_kit::component::ActiveTheme;
use gpui_kit::component::input::{Copy, Paste};
use gpui_kit::prelude::*;
use gpui_kit::{
    App, Bounds, ClipboardItem, Context, ElementId, EventEmitter, ExternalPaths, FocusHandle,
    Focusable, KeyBinding, KeyDownEvent, MouseButton, NoAction, Pixels, Point, Size, Subscription,
    Task, TestSupportExt, Window, canvas, div, point, size,
};

pub(crate) use self::choice::without_gaps;
use self::ime::TerminalInput;
use self::paint::{Frame, Metrics, Scene};
use crate::closed;
use crate::fill;
use crate::look::Look;
use crate::prefs;
use crate::terminals::Seat;
use crate::theme::layout;
use crate::widgets::quiet;

pub const KEY_CONTEXT: &str = "Terminal";

pub fn bind_keys(cx: &mut App) {
    cx.bind_keys(closed::open_bindings([
        KeyBinding::new("enter", NoAction, Some(KEY_CONTEXT)),
        KeyBinding::new("tab", NoAction, Some(KEY_CONTEXT)),
        KeyBinding::new("shift-tab", NoAction, Some(KEY_CONTEXT)),
        #[cfg(target_os = "macos")]
        KeyBinding::new("cmd-c", Copy, Some(KEY_CONTEXT)),
        #[cfg(target_os = "macos")]
        KeyBinding::new("cmd-v", Paste, Some(KEY_CONTEXT)),
        #[cfg(not(target_os = "macos"))]
        KeyBinding::new("ctrl-shift-c", Copy, Some(KEY_CONTEXT)),
        #[cfg(not(target_os = "macos"))]
        KeyBinding::new("ctrl-shift-v", Paste, Some(KEY_CONTEXT)),
    ]));
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TerminalViewEvent {
    Started,
    Found,
    Printed,
    Moved,
    Typed,
    TitleChanged,
    Exited(Option<i32>),
    Failed,
    NotTyped(u64),
}

enum Link {
    Starting,
    Live(Terminal),
    Failed(String),
}

pub struct TerminalView {
    key: u64,
    focus: FocusHandle,
    link: Link,
    launched_at: DateTime<Utc>,
    exit: Option<Option<i32>>,
    signal: Option<i32>,
    has_printed: bool,
    has_rested: Cell<bool>,
    title: Option<String>,
    snapshot: Option<Rc<Snapshot>>,
    stale: bool,
    origin: Point<Pixels>,
    cell: Size<Pixels>,
    selecting: bool,
    reporting: Option<Reported>,
    hovered: Option<(usize, usize)>,
    marked: String,
    wheel: f32,
    spare: Option<(Seat, SpawnOptions)>,
    was_found: bool,
    _pump: Task<()>,
    _focus: [Subscription; 2],
}

impl EventEmitter<TerminalViewEvent> for TerminalView {}

impl Focusable for TerminalView {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}

impl TerminalView {
    pub fn new(
        key: u64,
        options: SpawnOptions,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        Self::at(Seat::Here, key, options, window, cx)
    }

    pub(crate) fn at(
        seat: Seat,
        key: u64,
        options: SpawnOptions,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let focus = cx.focus_handle();
        let launched_at = time::now();
        let was_found = seat.was_found();
        let spare = (!was_found).then(|| (seat.clone(), options.clone()));
        let pump = Self::pump(seat, options, cx);
        cx.observe_global::<Look>(Self::takes_the_colours).detach();
        let focus_changes = [
            cx.on_focus(&focus, window, |this, _, cx| this.focus_changed(true, cx)),
            cx.on_blur(&focus, window, |this, _, cx| this.focus_changed(false, cx)),
        ];
        Self {
            key,
            focus,
            link: Link::Starting,
            launched_at,
            exit: None,
            signal: None,
            has_printed: false,
            has_rested: Cell::new(false),
            title: None,
            snapshot: None,
            stale: true,
            origin: point(Pixels::ZERO, Pixels::ZERO),
            cell: size(Pixels::ZERO, Pixels::ZERO),
            selecting: false,
            reporting: None,
            hovered: None,
            marked: String::new(),
            wheel: 0.,
            spare,
            was_found,
            _pump: pump,
            _focus: focus_changes,
        }
    }

    pub(crate) fn ends(&self) {
        match (&self.link, &self.spare) {
            (Link::Live(terminal), _) => drop(terminal.ends()),
            (Link::Starting, Some((seat, _))) => seat.ends(),
            _ => {}
        }
    }

    fn takes_the_colours(&mut self, cx: &mut Context<Self>) {
        let palette = palette::palette(cx);
        if let Link::Live(terminal) = &self.link {
            terminal.set_palette(palette);
        }
        let spare = self.spare.take();
        self.spare = spare.map(|(seat, options)| (seat, options.with_palette(palette)));
        self.stale = true;
        cx.notify();
    }

    pub fn is_running(&self) -> bool {
        matches!(self.link, Link::Live(_)) && self.exit.is_none()
    }

    pub fn has_ended(&self) -> bool {
        self.exit.is_some() || matches!(self.link, Link::Failed(_))
    }

    pub fn went_well(&self) -> bool {
        self.exit == Some(Some(0))
    }

    pub fn grid(&self) -> Option<GridSize> {
        match &self.link {
            Link::Live(terminal) => Some(terminal.size()),
            _ => None,
        }
    }

    pub fn focus(&self, window: &mut Window, cx: &mut App) {
        self.focus.focus(window, cx);
    }

    pub fn type_text(&mut self, text: &str, cx: &mut Context<Self>) {
        self.marked.clear();
        if let Link::Live(terminal) = &self.link {
            terminal.scroll(Scroll::Bottom);
            terminal.send_text(text);
            self.stale = true;
            cx.emit(TerminalViewEvent::Typed);
        }
        cx.notify();
    }

    fn compose(&mut self, text: &str, cx: &mut Context<Self>) {
        self.marked = text.to_owned();
        cx.notify();
    }

    fn cursor_bounds(&self) -> Option<Bounds<Pixels>> {
        let cursor = self.snapshot.as_ref()?.cursor?;
        let origin = point(
            self.origin.x + self.cell.width * cursor.column as f32,
            self.origin.y + self.cell.height * cursor.row as f32,
        );
        Some(Bounds::new(origin, self.cell))
    }

    fn attach(&mut self, terminal: Terminal, cx: &mut Context<Self>) {
        terminal.set_palette(palette::palette(cx));
        self.link = Link::Live(terminal);
        self.stale = true;
        cx.emit(match self.was_found {
            true => TerminalViewEvent::Found,
            false => TerminalViewEvent::Started,
        });
        cx.notify();
    }

    fn fail(&mut self, reason: String, cx: &mut Context<Self>) {
        self.link = Link::Failed(reason);
        cx.emit(TerminalViewEvent::Failed);
        cx.notify();
    }

    fn receive(&mut self, batch: Vec<TerminalEvent>, cx: &mut Context<Self>) {
        let mut has_moved = false;
        for event in batch {
            match event {
                TerminalEvent::Wakeup => {
                    if !std::mem::replace(&mut self.has_printed, true) {
                        cx.emit(TerminalViewEvent::Printed);
                    }
                    has_moved = true;
                }
                TerminalEvent::Bell => {}
                TerminalEvent::NotTyped(bytes) => {
                    tracing::warn!(bytes, "a program does not read what is typed");
                    cx.emit(TerminalViewEvent::NotTyped(bytes));
                }
                TerminalEvent::Signalled(signal) => self.signal = Some(signal),
                TerminalEvent::Title(title) => {
                    self.title = Some(title);
                    cx.emit(TerminalViewEvent::TitleChanged);
                }
                TerminalEvent::TitleReset => {
                    self.title = None;
                    cx.emit(TerminalViewEvent::TitleChanged);
                }
                TerminalEvent::Copy(text) => {
                    cx.write_to_clipboard(ClipboardItem::new_string(text));
                }
                TerminalEvent::Exited(code) => {
                    if self.exit.is_none() {
                        self.exit = Some(code);
                        cx.emit(TerminalViewEvent::Exited(code));
                    }
                }
            }
        }
        if has_moved {
            cx.emit(TerminalViewEvent::Moved);
        }
        cx.notify();
    }

    fn focus_changed(&mut self, focused: bool, cx: &mut Context<Self>) {
        if let Link::Live(terminal) = &self.link {
            terminal.focus(focused);
        }
        if !focused {
            self.marked.clear();
        }
        cx.notify();
    }

    fn key_down(&mut self, event: &KeyDownEvent, _: &mut Window, cx: &mut Context<Self>) {
        let Link::Live(terminal) = &self.link else {
            return;
        };
        let option_as_meta = prefs::read(cx).option_as_meta;
        let Some(press) = keys::key_press(&event.keystroke, option_as_meta) else {
            return;
        };
        let pages = press.mods.shift && !press.mods.ctrl && !press.mods.alt;
        let handled = match press.key {
            Key::PageUp if pages && !terminal.modes().alt_screen => {
                terminal.scroll(Scroll::PageUp);
                true
            }
            Key::PageDown if pages && !terminal.modes().alt_screen => {
                terminal.scroll(Scroll::PageDown);
                true
            }
            _ => terminal.key(&press),
        };
        if handled {
            self.stale = true;
            cx.emit(TerminalViewEvent::Typed);
            cx.stop_propagation();
            cx.notify();
        }
    }

    fn copy(&mut self, _: &Copy, _: &mut Window, cx: &mut Context<Self>) {
        if let Link::Live(terminal) = &self.link
            && let Some(text) = terminal.selection_text().filter(|text| !text.is_empty())
        {
            cx.write_to_clipboard(ClipboardItem::new_string(text));
        }
    }

    fn layout(
        &mut self,
        bounds: Bounds<Pixels>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<Frame> {
        let metrics = Metrics::measure(window, cx);
        let padding = layout::TERMINAL_PADDING;
        self.origin = point(bounds.origin.x + padding, bounds.origin.y + padding);
        self.cell = metrics.cell;
        let Link::Live(terminal) = &self.link else {
            return None;
        };
        let fitted = GridSize::fit(
            f32::from(bounds.size.width - padding * 2.),
            f32::from(bounds.size.height - padding * 2.),
            f32::from(metrics.cell.width),
            f32::from(metrics.cell.height),
        );
        let resized = fitted != terminal.size();
        terminal.resize(fitted);
        if resized || self.stale || self.snapshot.is_none() || terminal.take_wakeup() {
            self.snapshot = Some(Rc::new(terminal.snapshot()));
            self.stale = false;
        }
        let snapshot = self.snapshot.as_ref()?;
        let scene = Scene {
            snapshot,
            origin: self.origin,
            metrics: &metrics,
            focused: self.focus.is_focused(window) && self.exit.is_none(),
            marked: &self.marked,
            selection: cx.theme().selection,
        };
        Some(Frame::build(&scene, window))
    }
}

impl Render for TerminalView {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if let Link::Failed(reason) = &self.link {
            return quiet(format!("The terminal did not start: {reason}"), cx).into_any_element();
        }
        let painter = cx.entity();
        let input = cx.entity();
        let focus = self.focus.clone();
        let landed_on = fill::hover(cx);
        div()
            .id(ElementId::from(("terminal", self.key)))
            .key_context(KEY_CONTEXT)
            .track_focus(&self.focus)
            .size_full()
            .bg(fill::inset(cx))
            .on_key_down(cx.listener(Self::key_down))
            .on_action(cx.listener(Self::copy))
            .on_action(cx.listener(Self::paste))
            .on_mouse_down(MouseButton::Left, cx.listener(Self::mouse_down))
            .on_mouse_down(MouseButton::Middle, cx.listener(Self::mouse_down))
            .on_mouse_down(MouseButton::Right, cx.listener(Self::mouse_down))
            .on_mouse_move(cx.listener(Self::mouse_move))
            .on_mouse_up(MouseButton::Left, cx.listener(Self::mouse_up))
            .on_mouse_up(MouseButton::Middle, cx.listener(Self::mouse_up))
            .on_mouse_up(MouseButton::Right, cx.listener(Self::mouse_up))
            .on_mouse_up_out(MouseButton::Left, cx.listener(Self::mouse_up))
            .on_scroll(cx.listener(Self::scrolled))
            .drag_over::<ExternalPaths>(move |style, _, _, _| style.bg(landed_on))
            .on_drop(cx.listener(Self::dropped))
            .child(
                canvas(
                    move |bounds, window, cx| {
                        painter.update(cx, |this, cx| this.layout(bounds, window, cx))
                    },
                    move |_, frame, window, cx| {
                        window.handle_input(&focus, TerminalInput { view: input }, cx);
                        if let Some(frame) = frame {
                            frame.paint(window, cx);
                        }
                    },
                )
                .size_full(),
            )
            .test_support()
            .into_any_element()
    }
}
