pub mod accent;
mod code;
pub mod community;
mod file;
pub mod font;
mod kit;
pub mod logo;
pub mod material;
pub(crate) mod native;
pub mod own;
pub(crate) mod pairs;
mod parts;
mod picture;
mod ready;
pub(crate) mod shade;
pub mod shelf;
#[cfg(test)]
mod tests;
mod write;

use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Arc, LazyLock};

use gpui_kit::{App, Global, Hsla, Rgba};

#[cfg(test)]
pub(crate) use self::community::tests::held;
use self::file::Source;
pub use self::file::{Mistake, Wrong};
#[cfg(test)]
pub(crate) use self::kit::written as hex;
pub use self::material::{Glass, Material};
pub use self::parts::{
    Accent, Agents, Code, Device, Diff, Drawn, Field, Ground, Ink, Line, Pills, Scroll, Sessions,
    Shares, State, Team, Terminal,
};
pub use self::picture::{Placed, page_of_the_usual, place};
pub use self::ready::{chosen, follow, name_of, named, ready, wanted};
use crate::code::{Highlighter, highlighter};
use crate::tokens::mix;

const SOFT_MIX: f32 = 0.55;
const IDLE_MIX: f32 = 0.81;
const AT_REST_MIX: f32 = 0.6;
const DARK: &str = "dark";
const BLACK: &str = include_str!("ready/black.toml");

static BLACK_LOOK: LazyLock<Look> = LazyLock::new(|| Look::read(BLACK, None).unwrap_or_default());
static WORN: AtomicU32 = AtomicU32::new(1);

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Fonts {
    pub words: Option<String>,
    pub code: Option<String>,
}

impl Fonts {
    pub fn asked(&self) -> impl Iterator<Item = &String> {
        [&self.words, &self.code].into_iter().flatten()
    }
}

#[derive(Clone)]
pub struct Look {
    pub id: String,
    pub is_dark: bool,
    pub revision: u32,
    has_own_fonts: bool,
    pub fonts: Fonts,
    pub ground: Ground,
    pub line: Line,
    pub ink: Ink,
    pub accent: Accent,
    pub state: State,
    pub diff: Diff,
    pub code: Code,
    pub drawn: Drawn,
    pub agents: Agents,
    pub sessions: Sessions,
    pub session_words: [Hsla; 6],
    pub pills: Pills,
    pub team: Team,
    pub terminal: Terminal,
    pub scroll: Scroll,
    pub device: Device,
    pub shares: Shares,
    pub field: Field,
    pub glass: Glass,
    pub highlighter: Arc<Highlighter>,
}

impl Global for Look {}

struct AsRead(Look);

impl Global for AsRead {}

pub(crate) fn as_read(cx: &App) -> &Look {
    cx.try_global::<AsRead>()
        .map_or_else(|| usual(), |read| &read.0)
}

pub trait ActiveLook {
    fn look(&self) -> &Look;
}

impl ActiveLook for App {
    fn look(&self) -> &Look {
        self.try_global::<Look>().unwrap_or_else(|| usual())
    }
}

fn colour(written: &str) -> Option<Hsla> {
    Rgba::try_from(written).ok().map(Hsla::from)
}

pub fn usual() -> &'static Look {
    &BLACK_LOOK
}

pub fn wear(look: &Look, bundled_fonts: bool, cx: &mut App) {
    let look = Look {
        revision: WORN.fetch_add(1, Ordering::Relaxed),
        has_own_fonts: bundled_fonts,
        ..look.clone()
    };
    let seen = material::seen(&look, crate::desk::of(cx));
    kit::dress(&seen, bundled_fonts, cx);
    cx.set_global(AsRead(look));
    cx.set_global(seen);
}

fn wear_as(look: &Look, cx: &mut App) {
    let bundled_fonts = cx.look().has_own_fonts;
    wear(look, bundled_fonts, cx);
}

pub(crate) fn wear_again(cx: &mut App) {
    let look = as_read(cx).clone();
    wear(&look, look.has_own_fonts, cx);
}

impl Default for Look {
    fn default() -> Self {
        Self {
            id: String::new(),
            is_dark: true,
            revision: 0,
            has_own_fonts: false,
            fonts: Fonts::default(),
            ground: Ground::default(),
            line: Line::default(),
            ink: Ink::default(),
            accent: Accent::default(),
            state: State::default(),
            diff: Diff::default(),
            code: Code::default(),
            drawn: Drawn::default(),
            agents: Agents::default(),
            sessions: Sessions::default(),
            session_words: Default::default(),
            pills: Pills::default(),
            team: Team::default(),
            terminal: Terminal::default(),
            scroll: Scroll::default(),
            device: Device::default(),
            shares: Shares::default(),
            field: Field::default(),
            glass: Glass::default(),
            highlighter: highlighter(Code::default()),
        }
    }
}

impl Look {
    fn is_like(&self, other: &Look) -> bool {
        let own = (self.ground, self.line, self.ink, self.accent, self.state);
        let rest = (self.diff, self.code, self.drawn, self.agents, self.team);
        let last = (
            self.terminal,
            self.scroll,
            self.shares,
            self.field,
            self.glass,
        );
        let marks = (self.sessions, self.pills);
        own == (
            other.ground,
            other.line,
            other.ink,
            other.accent,
            other.state,
        ) && rest
            == (
                other.diff,
                other.code,
                other.drawn,
                other.agents,
                other.team,
            )
            && last
                == (
                    other.terminal,
                    other.scroll,
                    other.shares,
                    other.field,
                    other.glass,
                )
            && marks == (other.sessions, other.pills)
            && self.fonts == other.fonts
    }

    pub fn read(text: &str, base: Option<&Look>) -> Result<Self, Mistake> {
        let from = &mut Source::parse(text)?;
        let is_dark = from.head::<String>("kind")? == DARK;
        Self::read_as(from.head("id")?, is_dark, from, base)
    }

    fn read_as(
        id: String,
        is_dark: bool,
        from: &mut Source,
        base: Option<&Look>,
    ) -> Result<Self, Mistake> {
        let ground = Ground::read(from, base.map(|base| &base.ground))?;
        let code = Code::read(from, base.map(|base| &base.code))?;
        let ink = Ink::read(from, base.map(|base| &base.ink), &ground)?;
        let glass = Glass::read(from, base.map(|base| &base.glass), (&ground, &ink), is_dark)?;
        let sessions = Sessions::read(from, base.map(|base| &base.sessions))?;
        let mut look = Self {
            id,
            is_dark,
            revision: 0,
            has_own_fonts: false,
            fonts: Fonts {
                words: from.maybe("font", "ui")?,
                code: from.maybe("font", "mono")?,
            },
            ground,
            line: Line::read(from, base.map(|base| &base.line))?,
            ink,
            accent: Accent::read(from, base.map(|base| &base.accent))?,
            state: State::read(from, base.map(|base| &base.state))?,
            diff: Diff::read(from, base.map(|base| &base.diff))?,
            code,
            drawn: Drawn::read(from, base.map(|base| &base.drawn))?,
            agents: Agents::read(from, base.map(|base| &base.agents))?,
            session_words: sessions.inks,
            sessions,
            pills: Pills::read(from, base.map(|base| &base.pills))?,
            team: Team::read(from, base.map(|base| &base.team))?,
            terminal: Terminal::read(from, base.map(|base| &base.terminal))?,
            scroll: Scroll::read(from, base.map(|base| &base.scroll))?,
            device: Device::read(from, base.map(|base| &base.device))?,
            shares: Shares::read(from, base.map(|base| &base.shares))?,
            field: Field::read(from, base.map(|base| &base.field))?,
            glass,
            highlighter: highlighter(code),
        };
        let (written, text) = (look.sessions.inks, pairs::least_of_text(&look));
        pairs::marked(&mut look, &[], &[], text);
        look.sessions.inks = written;
        Ok(look)
    }
}

impl Ink {
    fn read(from: &Source, base: Option<&Self>, ground: &Ground) -> Result<Self, Mistake> {
        let text = from.value("ink", "text", base.map(|base| base.text))?;
        let quiet = from.value("ink", "quiet", base.map(|base| base.quiet))?;
        let soft = from.maybe("ink", "soft")?;
        let idle = from.maybe("ink", "idle")?;
        let at_rest = from.maybe("ink", "at_rest")?;
        let same = base.filter(|base| (base.text, base.quiet) == (text, quiet));
        let page = from.maybe::<Hsla>("ground", "page")?;
        let same = same.filter(|_| page.is_none());
        let soft = soft.or(same.map(|same| same.soft));
        let idle = idle.or(same.map(|same| same.idle));
        let at_rest = at_rest.or(same.map(|same| same.at_rest));
        Ok(Self {
            text,
            quiet,
            soft: soft.unwrap_or_else(|| mix(quiet, text, SOFT_MIX)),
            idle: idle.unwrap_or_else(|| mix(ground.page, quiet, IDLE_MIX)),
            at_rest: at_rest.unwrap_or_else(|| mix(ground.page, quiet, AT_REST_MIX)),
            control: from.value("ink", "control", base.map(|base| base.control))?,
            off: from.value("ink", "off", base.map(|base| base.off))?,
        })
    }
}
