use std::borrow::Cow;
use std::process::ExitStatus;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Mutex, OnceLock, PoisonError};

use alacritty_terminal::event::{Event, EventListener};
use alacritty_terminal::event_loop::{EventLoopSender, Msg};
use tokio::sync::mpsc::UnboundedSender;

use crate::color::Palette;
use crate::event::TerminalEvent;
use crate::grid_size::GridSize;

pub(crate) enum Order {
    Input(Cow<'static, [u8]>),
    Resize(GridSize),
    Palette(Palette),
    Leave,
    End,
}

pub(crate) type Hands = Box<dyn Fn(Order) -> bool + Send + Sync>;

pub(crate) enum Way {
    Own(EventLoopSender),
    Far(Hands),
}

impl Way {
    fn send(&self, order: Order) -> bool {
        match self {
            Way::Own(sender) => {
                let message = match order {
                    Order::Input(bytes) => Msg::Input(bytes),
                    Order::Resize(size) => Msg::Resize(size.window()),
                    Order::Palette(_) => return true,
                    Order::Leave | Order::End => Msg::Shutdown,
                };
                sender.send(message).is_ok()
            }
            Way::Far(hands) => hands(order),
        }
    }
}

pub(crate) struct Shared {
    dirty: AtomicBool,
    exited: AtomicBool,
    size: AtomicU64,
    palette: Mutex<Palette>,
    way: OnceLock<Way>,
    events: UnboundedSender<TerminalEvent>,
}

impl Shared {
    pub(crate) fn new(
        size: GridSize,
        palette: Palette,
        events: UnboundedSender<TerminalEvent>,
    ) -> Self {
        Self {
            dirty: AtomicBool::new(false),
            exited: AtomicBool::new(false),
            size: AtomicU64::new(size.pack()),
            palette: Mutex::new(palette),
            way: OnceLock::new(),
            events,
        }
    }

    pub(crate) fn connect(&self, way: Way) {
        let _ = self.way.set(way);
    }

    fn answers(&self) -> bool {
        !matches!(self.way.get(), Some(Way::Far(_)))
    }

    pub(crate) fn palette(&self) -> Palette {
        *self.palette.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub(crate) fn set_palette(&self, palette: Palette) {
        *self.palette.lock().unwrap_or_else(PoisonError::into_inner) = palette;
        self.dirty.store(true, Ordering::Release);
    }

    pub(crate) fn size(&self) -> GridSize {
        GridSize::unpack(self.size.load(Ordering::Acquire))
    }

    pub(crate) fn set_size(&self, size: GridSize) {
        self.size.store(size.pack(), Ordering::Release);
    }

    pub(crate) fn take_dirty(&self) -> bool {
        self.dirty.swap(false, Ordering::AcqRel)
    }

    pub(crate) fn has_exited(&self) -> bool {
        self.exited.load(Ordering::Acquire)
    }

    pub(crate) fn send(&self, order: Order) -> bool {
        self.way.get().is_some_and(|way| way.send(order))
    }

    pub(crate) fn write(&self, bytes: impl Into<Cow<'static, [u8]>>) -> bool {
        let bytes = bytes.into();
        !bytes.is_empty() && !self.has_exited() && self.send(Order::Input(bytes))
    }

    pub(crate) fn emit(&self, event: TerminalEvent) {
        let _ = self.events.send(event);
    }

    pub(crate) fn wake(&self) {
        if !self.dirty.swap(true, Ordering::AcqRel) {
            self.emit(TerminalEvent::Wakeup);
        }
    }

    pub(crate) fn exit(&self, code: Option<i32>) {
        if !self.exited.swap(true, Ordering::AcqRel) {
            self.emit(TerminalEvent::Exited(code));
        }
    }
}

#[cfg(unix)]
fn signal_of(status: ExitStatus) -> Option<i32> {
    std::os::unix::process::ExitStatusExt::signal(&status)
}

#[cfg(not(unix))]
fn signal_of(_: ExitStatus) -> Option<i32> {
    None
}

#[derive(Clone)]
pub(crate) struct Proxy(pub(crate) std::sync::Arc<Shared>);

impl EventListener for Proxy {
    fn send_event(&self, event: Event) {
        let shared = &self.0;
        match event {
            Event::Wakeup => shared.wake(),
            Event::Title(title) => shared.emit(TerminalEvent::Title(title)),
            Event::ResetTitle => shared.emit(TerminalEvent::TitleReset),
            Event::Bell => shared.emit(TerminalEvent::Bell),
            Event::ClipboardStore(_, text) => shared.emit(TerminalEvent::Copy(text)),
            Event::ChildExit(status) => {
                if let Some(signal) = signal_of(status) {
                    shared.emit(TerminalEvent::Signalled(signal));
                }
                shared.exit(status.code());
            }
            Event::Exit => shared.exit(None),
            Event::PtyWrite(_) | Event::ColorRequest(..) | Event::TextAreaSizeRequest(_)
                if !shared.answers() => {}
            Event::PtyWrite(text) => {
                shared.write(text.into_bytes());
            }
            Event::ColorRequest(index, format) => {
                let color = shared.palette().by_index(index);
                shared.write(format(color.into()).into_bytes());
            }
            Event::TextAreaSizeRequest(format) => {
                shared.write(format(shared.size().window()).into_bytes());
            }
            Event::ClipboardLoad(..) | Event::CursorBlinkingChange | Event::MouseCursorDirty => {}
        }
    }
}
