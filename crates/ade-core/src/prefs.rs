mod appearance;
mod hints;
mod keys;
mod written;

use std::fs::{self, OpenOptions};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::process;
use std::sync::atomic::{AtomicU64, Ordering};

use ade_words::Tongue;
use serde::de::DeserializeOwned;
use serde::{Deserialize, Deserializer, Serialize};
use serde_json::Value;
use thiserror::Error;

pub use self::appearance::{Density, Glass, LookChoice, TEXT_SIZES, TextSize};
pub use self::hints::HintsSeen;
pub use self::keys::OwnKeys;
pub use self::written::NotUnderstood;
use crate::guest::Guest;
use crate::model::{Effort, ModelChoice};
use crate::phone::PhoneAsks;
use crate::session::PermissionMode;

pub const PREFS_FILE: &str = "settings.json";
pub const SMALLEST_FONT: f32 = 10.0;
const SMALLEST_WINDOW: u32 = 100_000;
pub const LARGEST_FONT: f32 = 20.0;
const USUAL_FONT: f32 = 12.0;

static WRITES: AtomicU64 = AtomicU64::new(0);

#[derive(Debug, Error)]
pub enum PrefsError {
    #[error("the settings file {path} could not be read: {source}")]
    Read { path: PathBuf, source: io::Error },
    #[error("the settings file {path} is not valid: {source}")]
    Parse {
        path: PathBuf,
        source: serde_json::Error,
    },
    #[error("the settings could not be saved to {path}: {source}")]
    Write { path: PathBuf, source: io::Error },
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Prefs {
    pub option_as_meta: bool,
    #[serde(deserialize_with = "known_or_usual")]
    pub vim_keys: bool,
    pub terminal_font_size: f32,
    pub system_notifications: bool,
    #[serde(deserialize_with = "on_unless_told")]
    pub sounds: bool,
    pub allow_device_tools: bool,
    #[serde(deserialize_with = "on_unless_told")]
    pub asks_before_final: bool,
    pub default_mode: PermissionMode,
    #[serde(deserialize_with = "known_or_usual")]
    pub default_model: ModelChoice,
    #[serde(deserialize_with = "known_or_usual")]
    pub default_effort: Effort,
    #[serde(deserialize_with = "on_unless_told")]
    pub orchestrator: bool,
    #[serde(deserialize_with = "known_or_usual")]
    pub team_by_size: bool,
    #[serde(deserialize_with = "known_or_usual")]
    pub compact_at: Option<u32>,
    pub reduce_motion: Option<bool>,
    #[serde(deserialize_with = "off_if_unclear")]
    pub look_for_releases: bool,
    #[serde(deserialize_with = "off_if_unclear")]
    pub updates_itself: bool,
    #[serde(deserialize_with = "known_or_usual")]
    pub look: LookChoice,
    #[serde(deserialize_with = "known_or_usual")]
    pub text_size: TextSize,
    #[serde(deserialize_with = "known_or_usual")]
    pub density: Density,
    #[serde(deserialize_with = "known_or_usual")]
    pub glass: Glass,
    #[serde(deserialize_with = "on_unless_told")]
    pub status_bar: bool,
    #[serde(deserialize_with = "known_or_usual")]
    pub phone_asks: PhoneAsks,
    #[serde(deserialize_with = "known_or_usual")]
    pub queue_phone: bool,
    #[serde(deserialize_with = "off_if_unclear")]
    pub lid_closed: bool,
    #[serde(deserialize_with = "off_if_unclear")]
    pub counts_me: bool,
    #[serde(deserialize_with = "known_or_usual")]
    pub menu_bar: Option<bool>,
    #[serde(deserialize_with = "off_if_unclear")]
    pub counts_what_opens: bool,
    #[serde(deserialize_with = "off_if_unclear")]
    pub asks_what_was_in_the_way: bool,
    pub local_model: LocalModel,
    #[serde(with = "appearance::tongue")]
    pub tongue: Option<Tongue>,
    #[serde(deserialize_with = "known_or_usual")]
    pub keys: OwnKeys,
    #[serde(deserialize_with = "known_or_usual")]
    pub hints: HintsSeen,
    #[serde(
        deserialize_with = "known_or_usual",
        skip_serializing_if = "Vec::is_empty"
    )]
    pub own_agents: Vec<Guest>,
    #[serde(skip)]
    pub not_understood: NotUnderstood,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(default)]
pub struct LocalModel {
    pub on: bool,
    pub port: u16,
    pub name: String,
}

impl Default for LocalModel {
    fn default() -> Self {
        Self {
            on: false,
            port: PORT_OF_OLLAMA,
            name: String::new(),
        }
    }
}

impl Default for Prefs {
    fn default() -> Self {
        Self {
            option_as_meta: true,
            vim_keys: false,
            terminal_font_size: USUAL_FONT,
            system_notifications: true,
            sounds: true,
            allow_device_tools: false,
            asks_before_final: true,
            default_mode: PermissionMode::Auto,
            default_model: ModelChoice::Opus,
            default_effort: Effort::High,
            orchestrator: true,
            team_by_size: false,
            compact_at: None,
            reduce_motion: None,
            look_for_releases: true,
            updates_itself: true,
            look: LookChoice::default(),
            text_size: TextSize::default(),
            density: Density::default(),
            glass: Glass::default(),
            status_bar: true,
            phone_asks: PhoneAsks::default(),
            queue_phone: false,
            lid_closed: false,
            counts_me: true,
            menu_bar: None,
            counts_what_opens: true,
            asks_what_was_in_the_way: true,
            local_model: LocalModel::default(),
            tongue: None,
            keys: OwnKeys::default(),
            hints: HintsSeen::default(),
            own_agents: Vec::new(),
            not_understood: NotUnderstood::default(),
        }
    }
}

const PORT_OF_OLLAMA: u16 = 11_434;
const SIGN_UNTIL_CHOSEN: bool = false;

impl Prefs {
    pub fn shows_a_sign_in_the_menu_bar(&self) -> bool {
        self.menu_bar.unwrap_or(SIGN_UNTIL_CHOSEN)
    }

    pub fn load(path: &Path) -> Result<Self, PrefsError> {
        let text = match fs::read_to_string(path) {
            Ok(text) => text,
            Err(missing) if missing.kind() == io::ErrorKind::NotFound => {
                return Ok(Self::default());
            }
            Err(source) => {
                return Err(PrefsError::Read {
                    path: path.to_owned(),
                    source,
                });
            }
        };
        let read = |source| PrefsError::Parse {
            path: path.to_owned(),
            source,
        };
        let mut prefs: Prefs = serde_json::from_str(&text).map_err(read)?;
        prefs.not_understood = written::left_out(serde_json::from_str(&text).map_err(read)?);
        Ok(prefs.within_limits())
    }

    pub fn save(&self, path: &Path) -> Result<(), PrefsError> {
        replace_file(path, &written::whole(&self.clone().within_limits()))
    }

    #[must_use]
    pub fn within_limits(mut self) -> Self {
        self.terminal_font_size = if self.terminal_font_size.is_finite() {
            self.terminal_font_size
                .round()
                .clamp(SMALLEST_FONT, LARGEST_FONT)
        } else {
            USUAL_FONT
        };
        self.compact_at = self.compact_at.map(|tokens| tokens.max(SMALLEST_WINDOW));
        self.text_size = TextSize::nearest(self.text_size.percent());
        self
    }
}

pub(crate) fn replace_file(path: &Path, value: &impl Serialize) -> Result<(), PrefsError> {
    let failed = |source| PrefsError::Write {
        path: path.to_owned(),
        source,
    };
    let text =
        serde_json::to_string_pretty(value).map_err(|problem| failed(io::Error::other(problem)))?;
    if let Some(folder) = path.parent() {
        fs::create_dir_all(folder).map_err(failed)?;
    }
    let staged = staging(path);
    let written = write_new(&staged, &text).and_then(|()| fs::rename(&staged, path));
    if written.is_err() {
        let _ = fs::remove_file(&staged);
    }
    written.map_err(failed)
}

fn known_or_usual<'de, D, T>(source: D) -> Result<T, D::Error>
where
    D: Deserializer<'de>,
    T: DeserializeOwned + Default,
{
    let written = Value::deserialize(source)?;
    Ok(serde_json::from_value(written).unwrap_or_default())
}

fn on_unless_told<'de, D: Deserializer<'de>>(source: D) -> Result<bool, D::Error> {
    Ok(Value::deserialize(source)?.as_bool().unwrap_or(true))
}

fn off_if_unclear<'de, D: Deserializer<'de>>(source: D) -> Result<bool, D::Error> {
    Ok(Value::deserialize(source)?.as_bool().unwrap_or(false))
}

fn staging(path: &Path) -> PathBuf {
    let turn = WRITES.fetch_add(1, Ordering::Relaxed);
    let mut name = path.file_name().unwrap_or_default().to_os_string();
    name.push(format!(".{}-{turn}.new", process::id()));
    path.with_file_name(name)
}

fn write_new(path: &Path, text: &str) -> io::Result<()> {
    let mut file = OpenOptions::new().write(true).create_new(true).open(path)?;
    file.write_all(text.as_bytes())?;
    file.write_all(b"\n")?;
    file.sync_all()
}
