use std::collections::HashSet;
use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::error::ProjectError;
use crate::safe::{leads_outside, replace};

pub const CONFIG_FILE: &str = ".ade/config.toml";
pub const DEFAULT_RETRIES: u32 = 3;
pub const DEFAULT_TIMEOUT_SECONDS: u64 = 600;
pub const RETRY_RANGE: std::ops::RangeInclusive<u32> = 0..=10;
pub const TIMEOUT_RANGE: std::ops::RangeInclusive<u64> = 10..=3_000;
pub const DEFAULT_SLOTS: u8 = 2;
pub const SLOT_RANGE: std::ops::RangeInclusive<u8> = 1..=4;
const MAX_CHECKS: usize = 12;

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Config {
    #[serde(default, skip_serializing_if = "Run::is_empty")]
    pub run: Run,
    #[serde(default, skip_serializing_if = "Gates::is_untouched")]
    pub gates: Gates,
    #[serde(default, skip_serializing_if = "Worktrees::is_untouched")]
    pub worktrees: Worktrees,
    #[serde(flatten)]
    pub other: toml::Table,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Worktrees {
    #[serde(default = "default_slots")]
    pub slots: u8,
}

impl Default for Worktrees {
    fn default() -> Self {
        Self {
            slots: DEFAULT_SLOTS,
        }
    }
}

impl Worktrees {
    pub fn is_untouched(&self) -> bool {
        *self == Self::default()
    }

    pub fn validate(&self) -> Result<(), String> {
        if SLOT_RANGE.contains(&self.slots) {
            Ok(())
        } else {
            Err(format!(
                "worktrees.slots must be between {} and {}",
                SLOT_RANGE.start(),
                SLOT_RANGE.end()
            ))
        }
    }
}

fn default_slots() -> u8 {
    DEFAULT_SLOTS
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Run {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub setup: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dev: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub preview: Option<String>,
}

impl Run {
    pub fn commands(&self) -> [Option<&str>; 2] {
        [self.setup.as_deref(), self.dev.as_deref()]
    }

    pub fn validate(&self) -> Result<(), String> {
        let lines = [&self.setup, &self.dev, &self.preview];
        if lines
            .into_iter()
            .flatten()
            .any(|line| line.chars().any(char::is_control))
        {
            return Err(
                "a run command has a line break or a control character: write it as one line"
                    .to_owned(),
            );
        }
        Ok(())
    }

    pub fn is_empty(&self) -> bool {
        self.setup.is_none() && self.dev.is_none() && self.preview.is_none()
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Gates {
    #[serde(default = "default_retries")]
    pub retries: u32,
    #[serde(default = "default_timeout")]
    pub timeout_seconds: u64,
    #[serde(default, rename = "check", skip_serializing_if = "Vec::is_empty")]
    pub checks: Vec<Check>,
}

impl Default for Gates {
    fn default() -> Self {
        Self {
            retries: DEFAULT_RETRIES,
            timeout_seconds: DEFAULT_TIMEOUT_SECONDS,
            checks: Vec::new(),
        }
    }
}

impl Gates {
    pub fn of(checks: impl IntoIterator<Item = Check>) -> Self {
        Self {
            checks: checks.into_iter().collect(),
            ..Self::default()
        }
    }

    pub fn starting_with(&self, first: &[String]) -> Self {
        let mut ordered = self.clone();
        ordered
            .checks
            .sort_by_key(|check| !first.contains(&check.name));
        ordered
    }

    pub fn is_untouched(&self) -> bool {
        *self == Self::default()
    }

    pub fn validate(&self) -> Result<(), String> {
        if !RETRY_RANGE.contains(&self.retries) {
            return Err(format!(
                "retries must be between {} and {}",
                RETRY_RANGE.start(),
                RETRY_RANGE.end()
            ));
        }
        if !TIMEOUT_RANGE.contains(&self.timeout_seconds) {
            return Err(format!(
                "timeout_seconds must be between {} and {}",
                TIMEOUT_RANGE.start(),
                TIMEOUT_RANGE.end()
            ));
        }
        if self.checks.len() > MAX_CHECKS {
            return Err(format!("at most {MAX_CHECKS} checks are supported"));
        }
        let mut names = HashSet::new();
        for check in &self.checks {
            if check.name.trim().is_empty() {
                return Err("a check has no name".to_owned());
            }
            if check.run.trim().is_empty() {
                return Err(format!("the check {} has no command", check.name));
            }
            if check
                .name
                .chars()
                .chain(check.run.chars())
                .any(char::is_control)
            {
                return Err(format!(
                    "the check {} has a line break or a control character: write it as one line",
                    check.name.escape_default()
                ));
            }
            if !names.insert(check.name.as_str()) {
                return Err(format!("two checks are named {}", check.name));
            }
        }
        Ok(())
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Check {
    pub name: String,
    pub run: String,
}

impl Check {
    pub fn new(name: impl Into<String>, run: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            run: run.into(),
        }
    }
}

fn default_retries() -> u32 {
    DEFAULT_RETRIES
}

fn default_timeout() -> u64 {
    DEFAULT_TIMEOUT_SECONDS
}

impl Config {
    pub fn path(root: &Path) -> PathBuf {
        root.join(CONFIG_FILE)
    }

    pub fn parse(text: &str) -> Result<Self, String> {
        let config: Config = toml::from_str(text).map_err(|error| error.message().to_owned())?;
        config.run.validate()?;
        config.worktrees.validate()?;
        config.gates.validate()?;
        Ok(config)
    }

    pub fn to_text(&self) -> Result<String, String> {
        self.run.validate()?;
        self.worktrees.validate()?;
        self.gates.validate()?;
        toml::to_string_pretty(self).map_err(|error| error.to_string())
    }

    pub fn load(root: &Path) -> Result<Option<Self>, ProjectError> {
        let path = Self::path(root);
        let text = match fs::read_to_string(&path) {
            Ok(text) => text,
            Err(error) if error.kind() == ErrorKind::NotFound => return Ok(None),
            Err(source) => return Err(ProjectError::Unreadable { path, source }),
        };
        Self::parse(&text)
            .map(Some)
            .map_err(|reason| ProjectError::Config { path, reason })
    }

    pub fn save(&self, root: &Path) -> Result<(), ProjectError> {
        let path = Self::path(root);
        let text = self.to_text().map_err(|reason| ProjectError::Config {
            path: path.clone(),
            reason,
        })?;
        write_inside(root, &path, &text)
    }
}

pub(crate) fn write_inside(root: &Path, path: &Path, text: &str) -> Result<(), ProjectError> {
    if leads_outside(root, path) {
        return Err(ProjectError::LeadsOutside {
            path: path.to_path_buf(),
        });
    }
    let unwritable = |source| ProjectError::Unwritable {
        path: path.to_path_buf(),
        source,
    };
    if let Some(folder) = path.parent() {
        fs::create_dir_all(folder).map_err(unwritable)?;
    }
    replace(path, text).map_err(unwritable)
}
