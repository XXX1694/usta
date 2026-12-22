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

    pub fn word(self) -> &'static str {
        match self {
            Orientation::Portrait => "portrait",
            Orientation::Landscape => "landscape",
        }
    }
}

const NAMES: [&str; 4] = ["theme", "text size", "language", "orientation"];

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
        return Ok(Before::new("orientation", "", ""));
    }
    let side = if sideways { Side::Left } else { Side::Right };
    live.hand().turn_for_usta(side);
    if wait_until(TURN_PATIENCE, || is_sideways(live) == Some(sideways)) {
        return Ok(Before::new("orientation", "", back_from(side)));
    }
    live.hand().turn_for_usta(other(side));
    Err(DeviceError::Refused(NOT_TURNED.to_owned()))
}

pub fn turn_back(live: &Live, before: &Before) -> Result<(), DeviceError> {
    let side = match before.was() {
        "left" => Side::Left,
        "right" => Side::Right,
        _ => return Ok(()),
    };
    let _awake = live.keep_awake();
    let was = is_sideways(live);
    live.hand().turn_for_usta(side);
    if wait_until(TURN_PATIENCE, || is_sideways(live) != was) {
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

fn back_from(side: Side) -> &'static str {
    match other(side) {
        Side::Left => "left",
        Side::Right => "right",
    }
}
