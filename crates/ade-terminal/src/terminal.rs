use std::borrow::Cow;
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Arc;

use alacritty_terminal::event_loop::{EventLoop, Msg};
use alacritty_terminal::sync::FairMutex;
use alacritty_terminal::term::{Config, Term};
use alacritty_terminal::tty::{self, Options, Shell};
use tokio::sync::mpsc::{UnboundedReceiver, unbounded_channel};

use crate::color::Palette;
use crate::command::{Command, inherited_session_variables};
use crate::error::TerminalError;
use crate::event::TerminalEvent;
use crate::grid_size::GridSize;
use crate::input::{
    InputModes, KeyPress, MouseReport, encode_focus, encode_key, encode_mouse, encode_paste,
    wheel_as_keys,
};
use crate::locale;
use crate::proxy::{Proxy, Shared};
use crate::screen::{self, CellPoint, Scroll, SelectionKind};
use crate::snapshot::{self, Snapshot};
use crate::tidy::Tidying;

const DEFAULT_SCROLLBACK: usize = 10_000;
const HOST_VARIABLES: [&str; 2] = ["ALACRITTY_WINDOW_ID", "WINDOWID"];
const BASE_ENV: [(&str, &str); 3] = [
    ("TERM", "xterm-256color"),
    ("COLORTERM", "truecolor"),
    ("TERM_PROGRAM", "Usta"),
];

#[derive(Clone, Debug)]
pub struct SpawnOptions {
    pub command: Command,
    pub working_directory: Option<PathBuf>,
    pub env: Vec<(String, String)>,
    pub size: GridSize,
    pub palette: Palette,
    pub scrollback: usize,
}

impl SpawnOptions {
    pub fn new(command: Command) -> Self {
        Self {
            command,
            working_directory: None,
            env: Vec::new(),
            size: GridSize::default(),
            palette: Palette::default(),
            scrollback: DEFAULT_SCROLLBACK,
        }
    }

    pub fn in_directory(mut self, directory: impl Into<PathBuf>) -> Self {
        self.working_directory = Some(directory.into());
        self
    }

    pub fn with_env(mut self, name: impl Into<String>, value: impl Into<String>) -> Self {
        self.env.push((name.into(), value.into()));
        self
    }

    pub fn with_size(mut self, size: GridSize) -> Self {
        self.size = size;
        self
    }

    pub fn with_palette(mut self, palette: Palette) -> Self {
        self.palette = palette;
        self
    }

    pub fn with_scrollback(mut self, lines: usize) -> Self {
        self.scrollback = lines;
        self
    }
}

pub struct Terminal {
    term: Arc<FairMutex<Term<Proxy>>>,
    shared: Arc<Shared>,
    tidying: Arc<Tidying>,
}

impl Terminal {
    pub fn spawn(
        options: SpawnOptions,
    ) -> Result<(Self, UnboundedReceiver<TerminalEvent>), TerminalError> {
        if let Some(directory) = &options.working_directory
            && !directory.is_dir()
        {
            return Err(TerminalError::MissingDirectory(directory.clone()));
        }
        let (events, receiver) = unbounded_channel();
        let shared = Arc::new(Shared::new(options.size, options.palette, events));
        let proxy = Proxy(Arc::clone(&shared));
        let config = Config {
            scrolling_history: options.scrollback,
            ..Config::default()
        };
        let term = Arc::new(FairMutex::new(Term::new(
            config,
            &options.size,
            proxy.clone(),
        )));

        let mut unset = inherited_session_variables();
        unset.extend(HOST_VARIABLES.map(str::to_owned));
        unset.retain(|name| options.env.iter().all(|(given, _)| given != name));
        let command = options.command.without_variables(&unset);
        let mut env: HashMap<String, String> = BASE_ENV
            .iter()
            .map(|(name, value)| ((*name).to_owned(), (*value).to_owned()))
            .collect();
        env.extend(options.env);
        if let Some((name, value)) = locale::fallback(|name| {
            env.contains_key(name) || std::env::var_os(name).is_some_and(|value| !value.is_empty())
        }) {
            env.insert(name.to_owned(), value.to_owned());
        }
        let pty_options = Options {
            shell: Some(Shell::new(command.program, command.args)),
            working_directory: options.working_directory,
            drain_on_exit: true,
            env,
        };
        let size = options.size.window();
        let pty = ade_core::starts_alone(|| tty::new(&pty_options, size, 0))?;
        let event_loop = EventLoop::new(Arc::clone(&term), proxy, pty, true, false)?;
        shared.connect(event_loop.channel());
        drop(event_loop.spawn());
        let tidying = Arc::default();
        let terminal = Self {
            term,
            shared,
            tidying,
        };
        Ok((terminal, receiver))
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
        screen::resize(&mut self.term.lock(), size);
        self.shared.send(Msg::Resize(size.window()));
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
    }

    pub fn snapshot(&self) -> Snapshot {
        self.shared.take_dirty();
        let term = self.term.lock();
        if !screen::modes(&term).alt_screen && self.tidying.takes_what_is_owed() {
            self.tidying.ask(&self.term);
        }
        snapshot::capture(&term, &self.shared.palette())
    }

    pub fn screen_text(&self) -> String {
        snapshot::capture(&self.term.lock(), &self.shared.palette()).text()
    }

    pub fn lines(&self) -> Vec<String> {
        screen::lines(&self.term.lock())
    }

    pub fn whole_text(&self) -> String {
        screen::whole_text(&self.term.lock())
    }

    pub fn history(&self) -> usize {
        screen::history(&self.term.lock())
    }

    pub fn modes(&self) -> InputModes {
        screen::modes(&self.term.lock())
    }

    pub fn scroll(&self, scroll: Scroll) {
        screen::scroll(&mut self.term.lock(), scroll);
    }

    pub fn begin_selection(&self, kind: SelectionKind, at: CellPoint) {
        screen::begin_selection(&mut self.term.lock(), kind, at);
    }

    pub fn extend_selection(&self, to: CellPoint) {
        screen::extend_selection(&mut self.term.lock(), to);
    }

    pub fn clear_selection(&self) {
        screen::clear_selection(&mut self.term.lock());
    }

    pub fn selection_text(&self) -> Option<String> {
        screen::selection_text(&self.term.lock())
    }
}

impl Drop for Terminal {
    fn drop(&mut self) {
        self.shared.send(Msg::Shutdown);
    }
}
