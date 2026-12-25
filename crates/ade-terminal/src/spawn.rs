use std::collections::HashMap;
use std::path::PathBuf;

use alacritty_terminal::tty::{self, Options, Pty, Shell};

use crate::color::Palette;
use crate::command::{Command, inherited_session_variables};
use crate::error::TerminalError;
use crate::grid_size::GridSize;
use crate::locale;

pub const DEFAULT_SCROLLBACK: usize = 10_000;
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

    pub fn with_scrollback(mut self, scrollback: usize) -> Self {
        self.scrollback = scrollback;
        self
    }

    pub fn with_palette(mut self, palette: Palette) -> Self {
        self.palette = palette;
        self
    }
}

pub fn environment() -> Vec<(String, String)> {
    let mut unset = inherited_session_variables();
    unset.extend(HOST_VARIABLES.map(str::to_owned));
    let all = std::env::vars_os();
    let told =
        all.filter_map(|(name, value)| Some((name.into_string().ok()?, value.into_string().ok()?)));
    told.filter(|(name, _)| !unset.contains(name)).collect()
}

pub(crate) fn open(options: &SpawnOptions) -> Result<Pty, TerminalError> {
    if let Some(directory) = &options.working_directory
        && !directory.is_dir()
    {
        return Err(TerminalError::MissingDirectory(directory.clone()));
    }
    let mut unset = inherited_session_variables();
    unset.extend(HOST_VARIABLES.map(str::to_owned));
    unset.retain(|name| options.env.iter().all(|(given, _)| given != name));
    let command = options.command.clone().without_variables(&unset);
    let mut env: HashMap<String, String> = BASE_ENV
        .iter()
        .map(|(name, value)| ((*name).to_owned(), (*value).to_owned()))
        .collect();
    env.extend(options.env.iter().cloned());
    if let Some((name, value)) = locale::fallback(|name| {
        env.contains_key(name) || std::env::var_os(name).is_some_and(|value| !value.is_empty())
    }) {
        env.insert(name.to_owned(), value.to_owned());
    }
    let pty_options = Options {
        shell: Some(Shell::new(command.program, command.args)),
        working_directory: options.working_directory.clone(),
        drain_on_exit: true,
        env,
    };
    let size = options.size.window();
    Ok(ade_core::starts_alone(|| tty::new(&pty_options, size, 0))?)
}
