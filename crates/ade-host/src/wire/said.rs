use std::path::PathBuf;

use ade_bridge::{Asked, Caller, Card};
use ade_core::{SessionId, StoreError, StoreTrouble, TerminalId, WindowId};
use ade_terminal::{
    Command, Contrast, DEFAULT_SCROLLBACK, GridSize, Palette, Rgb, SpawnOptions, environment,
};
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::launch::{Kit, NightPhone};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Protocol {
    pub major: u16,
    pub minor: u16,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Hello {
    pub protocol: Protocol,
    pub build: String,
    #[serde(default)]
    pub window: WindowId,
    #[serde(default)]
    pub number: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Challenge {
    pub number: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Size {
    pub columns: u16,
    pub rows: u16,
    #[serde(default)]
    pub cell_width: u16,
    #[serde(default)]
    pub cell_height: u16,
}

impl From<Size> for GridSize {
    fn from(size: Size) -> Self {
        Self::new(size.columns, size.rows).with_cell(size.cell_width, size.cell_height)
    }
}

impl From<GridSize> for Size {
    fn from(size: GridSize) -> Self {
        Self {
            columns: size.columns,
            rows: size.rows,
            cell_width: size.cell_width,
            cell_height: size.cell_height,
        }
    }
}

type Shade = [u8; 3];

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Shades {
    pub ansi: [Shade; 16],
    pub foreground: Shade,
    pub background: Shade,
    pub cursor: Shade,
}

impl From<Palette> for Shades {
    fn from(palette: Palette) -> Self {
        let shade = |color: Rgb| [color.r, color.g, color.b];
        Self {
            ansi: palette.ansi.map(shade),
            foreground: shade(palette.foreground),
            background: shade(palette.background),
            cursor: shade(palette.cursor),
        }
    }
}

impl From<Shades> for Palette {
    fn from(shades: Shades) -> Self {
        let color = |[r, g, b]: Shade| Rgb::new(r, g, b);
        Self {
            ansi: shades.ansi.map(color),
            foreground: color(shades.foreground),
            background: color(shades.background),
            cursor: color(shades.cursor),
            least_contrast: Contrast::default(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Spawn {
    pub terminal: TerminalId,
    #[serde(default)]
    pub session: Option<SessionId>,
    pub program: String,
    #[serde(default)]
    pub args: Vec<String>,
    #[serde(default)]
    pub folder: Option<PathBuf>,
    #[serde(default)]
    pub env: Vec<(String, String)>,
    pub size: Size,
    pub palette: Shades,
    #[serde(default = "usual_scrollback")]
    pub scrollback: usize,
    #[serde(default)]
    pub about: Value,
}

fn usual_scrollback() -> usize {
    DEFAULT_SCROLLBACK
}

impl Spawn {
    pub fn of(terminal: TerminalId, session: Option<SessionId>, options: &SpawnOptions) -> Self {
        Self {
            terminal,
            session,
            program: options.command.program.clone(),
            args: options.command.args.clone(),
            folder: options.working_directory.clone(),
            env: environment()
                .into_iter()
                .chain(options.env.clone())
                .collect(),
            size: options.size.into(),
            palette: options.palette.into(),
            scrollback: options.scrollback,
            about: Value::Null,
        }
    }

    pub fn about(self, about: Value) -> Self {
        Self { about, ..self }
    }

    pub fn options(&self) -> SpawnOptions {
        let command = Command::new(self.program.clone(), self.args.clone());
        let mut options = SpawnOptions::new(command)
            .with_size(self.size.into())
            .with_palette(self.palette.into())
            .with_scrollback(self.scrollback.min(DEFAULT_SCROLLBACK));
        options.working_directory.clone_from(&self.folder);
        options.env.clone_from(&self.env);
        options
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum When {
    Now,
    WhenIdle,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct End {
    pub code: Option<i32>,
    pub signal: Option<i32>,
    #[serde(default)]
    pub by_usta: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Seen {
    pub terminal: TerminalId,
    #[serde(default)]
    pub session: Option<SessionId>,
    #[serde(default)]
    pub title: Option<String>,
    pub size: Size,
    #[serde(default)]
    pub ended: Option<End>,
    #[serde(default)]
    pub about: Value,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Welcome {
    pub protocol: Protocol,
    pub build: String,
    pub pid: u32,
    #[serde(default)]
    pub terminals: Vec<Seen>,
    #[serde(default)]
    pub heard: u64,
    #[serde(default)]
    pub refused: Vec<u64>,
    #[serde(default)]
    pub ledger: LedgerIs,
    #[serde(default)]
    pub leaves_somebody: bool,
    #[serde(default)]
    pub guests: usize,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Shown {
    pub terminal: TerminalId,
    pub seq: u64,
    #[serde(default)]
    pub title: Option<String>,
    pub size: Size,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Leaves {
    Stopped,
    Idle,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Refusal {
    #[serde(default)]
    pub terminal: Option<TerminalId>,
    #[serde(default)]
    pub event: Option<u64>,
    pub why: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct NotWritten {
    pub trouble: StoreTrouble,
    #[serde(default)]
    pub is_damage: bool,
    pub said: String,
}

impl NotWritten {
    pub(crate) fn nowhere() -> Self {
        Self {
            trouble: StoreTrouble::Unknown,
            is_damage: false,
            said: "this host has no history".to_owned(),
        }
    }
}

impl From<NotWritten> for StoreError {
    fn from(refused: NotWritten) -> Self {
        let NotWritten {
            trouble,
            is_damage,
            said,
        } = refused;
        StoreError::AtTheHost {
            trouble,
            is_damage,
            said,
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LedgerIs {
    #[default]
    Nowhere,
    Opening {
        copies: bool,
    },
    Open,
    Failing(StoreTrouble),
    Shut(NotWritten),
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct NamesAsked {
    #[serde(flatten)]
    pub asked: Asked,
    #[serde(default)]
    pub apart: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", content = "of", rename_all = "snake_case")]
pub enum ToolAsked {
    Call(Asked),
    Names(NamesAsked),
    Heard {
        session: SessionId,
        tool_use: String,
        by: Caller,
    },
    PlanOf {
        session: SessionId,
        tool: String,
        arguments: Value,
    },
    TypesAPassword {
        session: SessionId,
        arguments: Value,
    },
    Stands(Card),
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ToolAsk {
    pub call: u64,
    pub asked: ToolAsked,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Outfit {
    pub kit: Kit,
    pub worktrees: PathBuf,
    #[serde(default)]
    pub phone: NightPhone,
    #[serde(default)]
    pub lid_closed: bool,
    #[serde(default)]
    pub menu_bar: bool,
}
