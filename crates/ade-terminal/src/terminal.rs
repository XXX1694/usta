use std::borrow::Cow;
use std::sync::Arc;

use alacritty_terminal::event_loop::EventLoop;
use alacritty_terminal::term::{Config, Term};
use tokio::sync::mpsc::{UnboundedReceiver, unbounded_channel};

use crate::color::Palette;
use crate::error::TerminalError;
use crate::event::TerminalEvent;
use crate::grid_size::GridSize;
use crate::input::{
    InputModes, KeyPress, MouseReport, encode_focus, encode_key, encode_mouse, encode_paste,
    wheel_as_keys,
};
use crate::proxy::{Order, Proxy, Shared, Way};
use crate::screen::{self, CellPoint, Scroll, SelectionKind};
use crate::snapshot::{self, Snapshot};
use crate::spawn::{SpawnOptions, open};
use crate::tidy::Tidying;
use crate::turn::InTurn;

pub struct Terminal {
    pub(crate) term: InTurn<Proxy>,
    pub(crate) shared: Arc<Shared>,
    pub(crate) tidying: Arc<Tidying>,
}

pub(crate) fn blank(options: &SpawnOptions, size: GridSize, proxy: Proxy) -> Term<Proxy> {
    let config = Config {
        scrolling_history: options.scrollback,
        ..Config::default()
    };
    Term::new(config, &size, proxy)
}

impl Terminal {
    pub fn spawn(
        options: SpawnOptions,
    ) -> Result<(Self, UnboundedReceiver<TerminalEvent>), TerminalError> {
        let (events, receiver) = unbounded_channel();
        let shared = Arc::new(Shared::new(options.size, options.palette, events));
        let proxy = Proxy(Arc::clone(&shared));
        let term = blank(&options, options.size, proxy.clone());
        let term = InTurn::new(term);
        let pty = open(&options)?;
        let event_loop = EventLoop::new(term.for_its_reader(), proxy, pty, true, false)?;
        shared.connect(Way::Own(event_loop.channel()));
        drop(event_loop.spawn());
        let tidying = Arc::default();
        let terminal = Self {
            term,
            shared,
            tidying,
        };
        Ok((terminal, receiver))
    }

    pub fn ends(&self) -> bool {
        self.shared.send(Order::End)
    }

    pub fn write(&self, bytes: impl Into<Cow<'static, [u8]>>) -> bool {
        self.shared.write(bytes)
    }

    pub fn send_text(&self, text: &str) -> bool {
        self.write(text.as_bytes().to_vec())
    }

    pub fn key(&self, press: &KeyPress) -> bool {
        let Some(bytes) = encode_key(press, self.modes()) else {
            return false;
        };
        self.scroll(Scroll::Bottom);
        self.write(bytes)
    }

    pub fn paste(&self, text: &str) -> bool {
        self.scroll(Scroll::Bottom);
        self.write(encode_paste(text, self.modes()))
    }

    pub fn focus(&self, focused: bool) -> bool {
        encode_focus(focused, self.modes()).is_some_and(|bytes| self.write(bytes))
    }

    pub fn mouse(&self, report: MouseReport) -> bool {
        encode_mouse(report, self.modes()).is_some_and(|bytes| self.write(bytes))
    }

    pub fn wheel(&self, lines: i32) {
        if lines == 0 {
            return;
        }
        let count = usize::try_from(lines.unsigned_abs()).unwrap_or(usize::MAX);
        match wheel_as_keys(lines > 0, count, self.modes()) {
            Some(bytes) => {
                self.write(bytes);
            }
            None => self.scroll(Scroll::Lines(lines)),
        }
    }

    pub fn resize(&self, size: GridSize) {
        let known = self.shared.size();
        if size == known {
            return;
        }
        self.shared.set_size(size);
        self.term.with(|term| screen::resize(term, size));
        self.shared.send(Order::Resize(size));
        if size.columns != known.columns {
            self.tidying.ask(&self.term);
        }
    }

    pub fn size(&self) -> GridSize {
        self.shared.size()
    }

    pub fn has_exited(&self) -> bool {
        self.shared.has_exited()
    }

    pub fn take_wakeup(&self) -> bool {
        self.shared.take_dirty()
    }

    pub fn set_palette(&self, palette: Palette) {
        self.shared.set_palette(palette);
        self.shared.send(Order::Palette(palette));
    }

    pub fn snapshot(&self) -> Snapshot {
        self.shared.take_dirty();
        self.term.with(|term| {
            if !screen::modes(term).alt_screen && self.tidying.takes_what_is_owed() {
                self.tidying.ask(&self.term);
            }
            snapshot::capture(term, &self.shared.palette())
        })
    }

    pub fn screen_text(&self) -> String {
        let palette = self.shared.palette();
        self.term
            .with(|term| snapshot::capture(term, &palette).text())
    }

    pub fn lines(&self) -> Vec<String> {
        self.term.with(|term| screen::lines(term))
    }

    pub fn whole_text(&self) -> String {
        self.term.with(|term| screen::whole_text(term))
    }

    pub fn history(&self) -> usize {
        self.term.with(|term| screen::history(term))
    }

    pub fn modes(&self) -> InputModes {
        self.term.with(|term| screen::modes(term))
    }

    pub fn scroll(&self, scroll: Scroll) {
        self.term.with(|term| screen::scroll(term, scroll));
    }

    pub fn begin_selection(&self, kind: SelectionKind, at: CellPoint) {
        self.term
            .with(|term| screen::begin_selection(term, kind, at));
    }

    pub fn extend_selection(&self, to: CellPoint) {
        self.term.with(|term| screen::extend_selection(term, to));
    }

    pub fn clear_selection(&self) {
        self.term.with(screen::clear_selection);
    }

    pub fn selection_text(&self) -> Option<String> {
        self.term.with(|term| screen::selection_text(term))
    }
}

impl Drop for Terminal {
    fn drop(&mut self) {
        self.shared.send(Order::Leave);
    }
}

#[cfg(test)]
mod tests;
