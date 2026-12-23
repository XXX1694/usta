mod ime;
mod keys;
mod mouse;
mod paint;
pub mod palette;

use std::rc::Rc;

use ade_terminal::input::{Key, MouseButton as Reported};
use ade_terminal::{GridSize, Scroll, Snapshot, SpawnOptions, Terminal, TerminalEvent};
use gpui_kit::component::ActiveTheme;
use gpui_kit::component::input::{Copy, Paste};
use gpui_kit::prelude::*;
use gpui_kit::{
    App, Bounds, ClipboardItem, Context, ElementId, EventEmitter, FocusHandle, Focusable,
    KeyBinding, KeyDownEvent, MouseButton, NoAction, Pixels, Point, Size, Subscription, Task,
    TestSupportExt, Window, canvas, div, point, size,
};

use self::ime::TerminalInput;
use self::paint::{Frame, Metrics, Scene};
use crate::fill;
use crate::prefs;
use crate::theme::layout;
use crate::widgets::quiet;

pub const KEY_CONTEXT: &str = "Terminal";

pub fn bind_keys(cx: &mut App) {
    cx.bind_keys([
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
    ]);
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TerminalViewEvent {
    Started,
    Printed,
    TitleChanged,
    Exited(Option<i32>),
    Failed,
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
    exit: Option<Option<i32>>,
    signal: Option<i32>,
    has_printed: bool,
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
        let focus = cx.focus_handle();
        let spawn = cx.background_spawn(async move { Terminal::spawn(options) });
        let pump = cx.spawn(async move |this, cx| {
            let (terminal, mut events) = match spawn.await {
                Ok(started) => started,
                Err(error) => {
                    this.update(cx, |this, cx| this.fail(error.to_string(), cx))
                        .ok();
                    return;
                }
            };
            if this
                .update(cx, |this, cx| this.attach(terminal, cx))
                .is_err()
            {
                return;
            }
            while let Some(first) = events.recv().await {
                let mut batch = vec![first];
                while let Ok(next) = events.try_recv() {
                    batch.push(next);
                }
                if this.update(cx, |this, cx| this.receive(batch, cx)).is_err() {
                    break;
                }
            }
        });
        let focus_changes = [
            cx.on_focus(&focus, window, |this, _, cx| this.focus_changed(true, cx)),
            cx.on_blur(&focus, window, |this, _, cx| this.focus_changed(false, cx)),
        ];
        Self {
            key,
            focus,
            link: Link::Starting,
            exit: None,
            signal: None,
            has_printed: false,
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
            _pump: pump,
            _focus: focus_changes,
        }
    }

    pub fn title(&self) -> Option<&str> {
        self.title.as_deref()
    }

    pub fn exit(&self) -> Option<Option<i32>> {
        self.exit
    }

    pub fn signal(&self) -> Option<i32> {
        self.signal
    }

    pub fn last_lines(&self, count: usize) -> Option<String> {
        let screen = self.screen_text()?;
        let lines: Vec<&str> = screen
            .lines()
            .map(str::trim_end)
            .filter(|line| !line.trim().is_empty())
            .collect();
        let last = lines.get(lines.len().saturating_sub(count)..)?;
        (!last.is_empty()).then(|| last.join("\n"))
    }

    pub fn failure(&self) -> Option<&str> {
        match &self.link {
            Link::Failed(reason) => Some(reason),
            _ => None,
        }
    }

    pub fn is_running(&self) -> bool {
        matches!(self.link, Link::Live(_)) && self.exit.is_none()
    }

    pub fn has_ended(&self) -> bool {
        self.exit.is_some() || matches!(self.link, Link::Failed(_))
    }

    pub fn grid(&self) -> Option<GridSize> {
        match &self.link {
            Link::Live(terminal) => Some(terminal.size()),
            _ => None,
        }
    }

    pub fn screen_text(&self) -> Option<String> {
        match &self.link {
            Link::Live(terminal) => Some(terminal.screen_text()),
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
        self.link = Link::Live(terminal);
        self.stale = true;
        cx.emit(TerminalViewEvent::Started);
        cx.notify();
    }

    fn fail(&mut self, reason: String, cx: &mut Context<Self>) {
        self.link = Link::Failed(reason);
        cx.emit(TerminalViewEvent::Failed);
        cx.notify();
    }

    fn receive(&mut self, batch: Vec<TerminalEvent>, cx: &mut Context<Self>) {
        for event in batch {
            match event {
                TerminalEvent::Wakeup => {
                    if !std::mem::replace(&mut self.has_printed, true) {
                        cx.emit(TerminalViewEvent::Printed);
                    }
                }
                TerminalEvent::Bell => {}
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
        let option_as_meta = prefs::current(cx).option_as_meta;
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

    fn paste(&mut self, _: &Paste, _: &mut Window, cx: &mut Context<Self>) {
        if let Some(text) = cx.read_from_clipboard().and_then(|item| item.text()) {
            self.paste_text(&text, cx);
        }
    }

    pub fn paste_text(&mut self, text: &str, cx: &mut Context<Self>) {
        if let Link::Live(terminal) = &self.link {
            terminal.paste(text);
            self.stale = true;
            cx.notify();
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
