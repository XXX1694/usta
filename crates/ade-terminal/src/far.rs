use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use alacritty_terminal::vte::ansi::Processor;
use tokio::sync::mpsc::{UnboundedReceiver, unbounded_channel};

use crate::color::Palette;
use crate::event::TerminalEvent;
use crate::grid_size::GridSize;
use crate::proxy::{Order, Proxy, Shared, Way};
use crate::screen::{self, Scroll};
use crate::spawn::SpawnOptions;
use crate::terminal::{Terminal, blank};
use crate::turn::InTurn;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FarOrder {
    Input(Vec<u8>),
    Resize(GridSize),
    Palette(Palette),
    Leave,
    End,
}

impl From<Order> for FarOrder {
    fn from(order: Order) -> Self {
        match order {
            Order::Input(bytes) => FarOrder::Input(bytes.into_owned()),
            Order::Resize(size) => FarOrder::Resize(size),
            Order::Palette(palette) => FarOrder::Palette(palette),
            Order::Leave => FarOrder::Leave,
            Order::End => FarOrder::End,
        }
    }
}

pub struct FarEnd {
    term: InTurn<Proxy>,
    shared: Arc<Shared>,
    options: SpawnOptions,
    parser: Mutex<Processor>,
}

impl Terminal {
    pub fn far(
        options: SpawnOptions,
        orders: impl Fn(FarOrder) -> bool + Send + Sync + 'static,
    ) -> (Self, FarEnd, UnboundedReceiver<TerminalEvent>) {
        let (events, receiver) = unbounded_channel();
        let shared = Arc::new(Shared::new(options.size, options.palette, events));
        shared.connect(Way::Far(Box::new(move |order| orders(order.into()))));
        let term = blank(&options, options.size, Proxy(Arc::clone(&shared)));
        let term = InTurn::new(term);
        let end = FarEnd {
            term: term.clone(),
            shared: Arc::clone(&shared),
            options,
            parser: Mutex::new(Processor::new()),
        };
        let terminal = Self {
            term,
            shared,
            tidying: Arc::default(),
        };
        (terminal, end, receiver)
    }
}

impl FarEnd {
    fn parser(&self) -> MutexGuard<'_, Processor> {
        self.parser.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub fn shows(&self, size: GridSize, title: Option<String>, ansi: &[u8]) {
        let mut parser = self.parser();
        *parser = Processor::new();
        let mut fresh = blank(&self.options, size, Proxy(Arc::clone(&self.shared)));
        parser.advance(&mut fresh, ansi);
        self.shared.set_size(size);
        self.term.with(|term| {
            let looks_above = screen::above(term);
            let grown = screen::history(&fresh).saturating_sub(screen::history(term));
            *term = fresh;
            if looks_above > 0 {
                let lines = i32::try_from(looks_above + grown).unwrap_or(i32::MAX);
                screen::scroll(term, Scroll::Lines(lines));
            }
        });
        self.shared.emit(match title {
            Some(title) => TerminalEvent::Title(title),
            None => TerminalEvent::TitleReset,
        });
        self.shared.wake();
    }

    pub fn output(&self, bytes: &[u8]) {
        let mut parser = self.parser();
        self.term.with(|term| parser.advance(term, bytes));
        drop(parser);
        self.shared.wake();
    }

    pub fn holds_a_frame_back(&self) -> bool {
        self.parser().sync_bytes_count() > 0
    }

    pub fn shows_the_frame(&self) {
        let mut parser = self.parser();
        self.term.with(|term| parser.stop_sync(term));
        drop(parser);
        self.shared.wake();
    }

    pub fn was_not_given(&self, bytes: u64) {
        self.shared.emit(TerminalEvent::NotTyped(bytes));
    }

    pub fn was_let_go(&self) {
        self.shared.emit(TerminalEvent::LetGo);
    }

    pub fn ended(&self, code: Option<i32>, signal: Option<i32>) {
        if let Some(signal) = signal {
            self.shared.emit(TerminalEvent::Signalled(signal));
        }
        self.shared.exit(code);
    }
}
