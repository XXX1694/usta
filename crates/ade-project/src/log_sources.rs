use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use ade_core::ProjectId;
use serde::{Deserialize, Serialize};

use crate::error::ProjectError;
use crate::safe::{private_folder, replace_as};

const FOLDER: &str = "log-sources";
const FOR_THE_OWNER: u32 = 0o600;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct LogSource {
    pub name: String,
    pub command: String,
    #[serde(default)]
    pub was_on: bool,
}

#[derive(Default, Serialize, Deserialize)]
struct Written {
    #[serde(default)]
    sources: Vec<LogSource>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LogSources {
    folder: PathBuf,
}

impl LogSource {
    pub fn new(name: &str, command: &str) -> Option<Self> {
        let one_line = |text: &str| text.split_whitespace().collect::<Vec<_>>().join(" ");
        let (name, command) = (one_line(name), command.trim().replace(['\n', '\r'], " "));
        let is_whole = !name.is_empty() && !command.is_empty();
        is_whole.then_some(Self {
            name,
            command,
            was_on: false,
        })
    }
}

impl LogSources {
    pub fn at(home: &Path) -> Self {
        Self {
            folder: home.join(FOLDER),
        }
    }

    fn path(&self, project: ProjectId) -> PathBuf {
        self.folder.join(format!("{project}.toml"))
    }

    pub fn load(&self, project: ProjectId) -> Result<Vec<LogSource>, ProjectError> {
        let path = self.path(project);
        let text = match fs::read_to_string(&path) {
            Ok(text) => text,
            Err(error) if error.kind() == ErrorKind::NotFound => return Ok(Vec::new()),
            Err(source) => return Err(ProjectError::Unreadable { path, source }),
        };
        let written: Written = toml::from_str(&text).map_err(|error| ProjectError::Config {
            path,
            reason: error.message().to_owned(),
        })?;
        Ok(written.sources)
    }

    pub fn save(&self, project: ProjectId, sources: &[LogSource]) -> Result<(), ProjectError> {
        let path = self.path(project);
        let written = Written {
            sources: sources.to_vec(),
        };
        let text = toml::to_string_pretty(&written).map_err(|error| ProjectError::Config {
            path: path.clone(),
            reason: error.to_string(),
        })?;
        private_folder(&self.folder)
            .and_then(|()| replace_as(&path, text.as_bytes(), Some(FOR_THE_OWNER)))
            .map_err(|source| ProjectError::Unwritable { path, source })
    }
}
