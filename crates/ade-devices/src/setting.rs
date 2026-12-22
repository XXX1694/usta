use std::time::{Duration, Instant};

use crate::error::DeviceError;
use crate::live::{Live, Side};

const TURN_PATIENCE: Duration = Duration::from_secs(6);
const FIRST_PICTURE: Duration = Duration::from_secs(8);
const GLANCE: Duration = Duration::from_millis(50);
const NOT_TURNED: &str = "the app did not turn with the device";
const NO_TURNS: &str = "it cannot be turned from here";

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Theme {
    Light,
    Dark,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TextSize {
    Small,
    Normal,
    Large,
    Huge,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Orientation {
    Portrait,
    Landscape,
}

impl Theme {
    pub const ALL: [Theme; 2] = [Theme::Light, Theme::Dark];

    pub fn word(self) -> &'static str {
        match self {
            Theme::Light => "light",
            Theme::Dark => "dark",
        }
    }
}

impl TextSize {
    pub const ALL: [TextSize; 4] = [
        TextSize::Small,
        TextSize::Normal,
        TextSize::Large,
        TextSize::Huge,
    ];

    pub fn word(self) -> &'static str {
        match self {
            TextSize::Small => "small",
            TextSize::Normal => "normal",
            TextSize::Large => "large",
            TextSize::Huge => "huge",
        }
    }
}

impl Orientation {
    pub const ALL: [Orientation; 2] = [Orientation::Portrait, Orientation::Landscape];

    fn other(self) -> Self {
        match self {
            Orientation::Portrait => Orientation::Landscape,
            Orientation::Landscape => Orientation::Portrait,
        }
    }

    pub fn word(self) -> &'static str {
        match self {
            Orientation::Portrait => "portrait",
            Orientation::Landscape => "landscape",
        }
    }
}

const ORIENTATION: &str = "orientation";
const NAMES: [&str; 4] = ["theme", "text size", "language", ORIENTATION];
const BACK_BY: &str = " by ";
const SIDES: [Side; 2] = [Side::Left, Side::Right];

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Setting {
    Theme(Theme),
    TextSize(TextSize),
    Language(String),
    Orientation(Orientation),
}

impl Setting {
    pub fn name(&self) -> &'static str {
        let [theme, text_size, language, orientation] = NAMES;
        match self {
            Setting::Theme(_) => theme,
            Setting::TextSize(_) => text_size,
            Setting::Language(_) => language,
            Setting::Orientation(_) => orientation,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Before {
    pub setting: &'static str,
    pub(crate) app: String,
    pub(crate) was: String,
}

impl Before {
    pub fn new(setting: &'static str, app: impl Into<String>, was: impl Into<String>) -> Self {
        Self {
            setting,
            app: app.into(),
            was: was.into(),
        }
    }

    pub fn known(setting: &str, app: &str, was: &str) -> Option<Self> {
        let setting = NAMES.into_iter().find(|name| *name == setting)?;
        Some(Self::new(setting, app, was))
    }

    pub fn app(&self) -> &str {
        &self.app
    }

    pub fn was(&self) -> &str {
        &self.was
    }

    pub fn said(&self) -> &str {
        self.held_before().map_or(&self.was, |held| held.way.word())
    }

    fn held_before(&self) -> Option<Held> {
        if self.setting != ORIENTATION {
            return None;
        }
        let (way, back) = self.was.split_once(BACK_BY)?;
        let way = Orientation::ALL.into_iter().find(|it| it.word() == way)?;
        let back = SIDES.into_iter().find(|side| word_of(*side) == back)?;
        Some(Held { way, back })
    }
}

#[derive(Clone, Copy)]
struct Held {
    way: Orientation,
    back: Side,
}

fn is_sideways(live: &Live) -> Option<bool> {
    let pictures = live.pictures();
    let newest = pictures.borrow();
    newest.as_ref().map(|picture| picture.held.is_sideways())
}

fn wait_until(patience: Duration, done: impl Fn() -> bool) -> bool {
    let deadline = Instant::now() + patience;
    while !done() {
        if Instant::now() >= deadline {
            return false;
        }
        std::thread::sleep(GLANCE);
    }
    true
}

pub fn turn_to(live: &Live, wanted: Orientation) -> Result<Before, DeviceError> {
    if !live.status().borrow().source.grip.turns {
        return Err(DeviceError::Refused(NO_TURNS.to_owned()));
    }
    let _awake = live.keep_awake();
    if !wait_until(FIRST_PICTURE, || is_sideways(live).is_some()) {
        return Err(DeviceError::TimedOut(
            "the picture of the device".to_owned(),
        ));
    }
    let sideways = wanted == Orientation::Landscape;
    if is_sideways(live) == Some(sideways) {
        return Ok(Before::new(ORIENTATION, "", ""));
    }
    let side = if sideways { Side::Left } else { Side::Right };
    live.hand().turn_for_usta(side);
    if wait_until(TURN_PATIENCE, || is_sideways(live) == Some(sideways)) {
        let was = wanted.other().word();
        let back = word_of(other(side));
        return Ok(Before::new(
            ORIENTATION,
            "",
            format!("{was}{BACK_BY}{back}"),
        ));
    }
    live.hand().turn_for_usta(other(side));
    Err(DeviceError::Refused(NOT_TURNED.to_owned()))
}

pub fn turn_back(live: &Live, before: &Before) -> Result<(), DeviceError> {
    let Some(held) = before.held_before() else {
        return Ok(());
    };
    let _awake = live.keep_awake();
    if !wait_until(FIRST_PICTURE, || is_sideways(live).is_some()) {
        return Err(DeviceError::TimedOut(
            "the picture of the device".to_owned(),
        ));
    }
    let is_there = || is_sideways(live) == Some(held.way == Orientation::Landscape);
    if is_there() {
        return Ok(());
    }
    live.hand().turn_for_usta(held.back);
    if wait_until(TURN_PATIENCE, is_there) {
        Ok(())
    } else {
        Err(DeviceError::Refused(NOT_TURNED.to_owned()))
    }
}

fn other(side: Side) -> Side {
    match side {
        Side::Left => Side::Right,
        Side::Right => Side::Left,
    }
}

fn word_of(side: Side) -> &'static str {
    match side {
        Side::Left => "left",
        Side::Right => "right",
    }
}
