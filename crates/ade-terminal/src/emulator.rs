use std::borrow::Cow;

use alacritty_terminal::term::{Config, Term};
use alacritty_terminal::vte::ansi::Processor;

use crate::asks::{Asks, Listener};
use crate::boundary::Boundary;
use crate::color::Palette;
use crate::grid_size::GridSize;
use crate::input::{InputModes, encode_paste};
use crate::reading::{Reading, Screen};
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
    scrollback: usize,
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
            scrollback,
        }
    }

    pub fn with_palette(mut self, palette: Palette) -> Self {
        self.palette = palette;
        self
    }

    pub fn feed(&mut self, bytes: impl AsRef<[u8]>) {
        self.takes(bytes.as_ref());
    }

    pub fn takes<'a>(&mut self, bytes: &'a [u8]) -> Cow<'a, [u8]> {
        self.listener.forgets();
        let passed = self.boundary.passes(bytes);
        self.parser.advance(&mut self.term, &passed);
        passed
    }

    #[cfg(test)]
    pub(crate) fn held_back(&self) -> usize {
        self.boundary.held().len()
    }

    pub fn wears(&mut self, palette: Palette) {
        self.palette = palette;
    }

    pub fn asks(&mut self) -> Vec<Asks> {
        self.listener.asks(&self.palette, self.size)
    }

    pub fn replay(&mut self) -> Vec<u8> {
        self.replay_of(usize::MAX)
    }

    pub fn replay_within(&mut self, most: usize) -> Vec<u8> {
        let mut rows = self.scrollback;
        loop {
            let replay = self.replay_of(rows);
            if replay.len() <= most || rows == 0 {
                return replay;
            }
            rows = rows.saturating_mul(most) / replay.len() / 10 * 9;
        }
    }

    fn replay_of(&mut self, rows: usize) -> Vec<u8> {
        if self.parser.sync_bytes_count() > 0 {
            self.parser.stop_sync(&mut self.term);
        }
        let mut all = replay::of(&mut self.term, rows);
        all.extend_from_slice(self.boundary.open());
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

    pub fn lines(&self) -> Vec<String> {
        screen::lines(&self.term)
    }

    pub fn reading(&self) -> Reading {
        Screen::of(&self.lines()).reading()
    }

    pub fn draft(&self) -> Option<String> {
        Screen::of(&self.lines()).draft()
    }

    pub fn is_free_for_a_message(&self) -> bool {
        self.reading() != Reading::Asks
    }

    pub fn pasted(&self, text: &str) -> Vec<u8> {
        encode_paste(text, self.modes())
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
