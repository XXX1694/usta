use alacritty_terminal::term::{Config, Term};
use alacritty_terminal::vte::ansi::Processor;

use crate::asks::{Asks, Listener};
use crate::boundary::Boundary;
use crate::color::Palette;
use crate::grid_size::GridSize;
use crate::input::InputModes;
use crate::replay;
use crate::screen::{self, CellPoint, Scroll, SelectionKind};
use crate::snapshot::{self, Snapshot};

pub struct Emulator {
    term: Term<Listener>,
    listener: Listener,
    parser: Processor,
    boundary: Boundary,
    palette: Palette,
    size: GridSize,
}

impl Emulator {
    pub fn new(size: GridSize) -> Self {
        Self::with_scrollback(size, Config::default().scrolling_history)
    }

    pub fn with_scrollback(size: GridSize, scrollback: usize) -> Self {
        let config = Config {
            scrolling_history: scrollback,
            ..Config::default()
        };
        let listener = Listener::default();
        Self {
            term: Term::new(config, &size, listener.clone()),
            listener,
            parser: Processor::new(),
            boundary: Boundary::default(),
            palette: Palette::default(),
            size,
        }
    }

    pub fn with_palette(mut self, palette: Palette) -> Self {
        self.palette = palette;
        self
    }

    pub fn feed(&mut self, bytes: impl AsRef<[u8]>) {
        self.listener.forgets();
        self.boundary.passes(bytes.as_ref());
        self.parser.advance(&mut self.term, bytes.as_ref());
    }

    pub fn wears(&mut self, palette: Palette) {
        self.palette = palette;
    }

    pub fn asks(&mut self) -> Vec<Asks> {
        self.listener.asks(&self.palette, self.size)
    }

    pub fn replay(&mut self) -> Vec<u8> {
        if self.parser.sync_bytes_count() > 0 {
            self.parser.stop_sync(&mut self.term);
        }
        let mut all = replay::of(&mut self.term);
        all.extend_from_slice(self.boundary.begun());
        all
    }

    pub fn size(&self) -> GridSize {
        self.size
    }

    pub fn resize(&mut self, size: GridSize) {
        self.size = size;
        screen::resize(&mut self.term, size);
    }

    pub fn snapshot(&self) -> Snapshot {
        snapshot::capture(&self.term, &self.palette)
    }

    pub fn foot(&self, count: usize) -> Vec<String> {
        screen::foot(&self.term, count)
    }

    pub fn whole_text(&self) -> String {
        screen::whole_text(&self.term)
    }

    pub fn modes(&self) -> InputModes {
        screen::modes(&self.term)
    }

    pub fn scroll(&mut self, scroll: Scroll) {
        screen::scroll(&mut self.term, scroll);
    }

    pub fn begin_selection(&mut self, kind: SelectionKind, at: CellPoint) {
        screen::begin_selection(&mut self.term, kind, at);
    }

    pub fn extend_selection(&mut self, to: CellPoint) {
        screen::extend_selection(&mut self.term, to);
    }

    pub fn clear_selection(&mut self) {
        screen::clear_selection(&mut self.term);
    }

    pub fn selection_text(&self) -> Option<String> {
        screen::selection_text(&self.term)
    }
}
