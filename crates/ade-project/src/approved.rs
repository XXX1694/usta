use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use ade_core::ProjectId;

use crate::config::Gates;
use crate::error::ProjectError;
use crate::safe::{private_folder, replace_as};

const FOLDER: &str = "gates";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Standing {
    NoChecks,
    Waiting,
    Approved,
    Changed,
}

pub fn standing(configured: Option<&Gates>, approved: Option<&Gates>) -> Standing {
    let configured = configured.filter(|gates| !gates.checks.is_empty());
    match (configured, approved) {
        (None, None) => Standing::NoChecks,
        (Some(_), None) => Standing::Waiting,
        (Some(configured), Some(approved)) if configured == approved => Standing::Approved,
        (_, Some(_)) => Standing::Changed,
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Approvals {
    folder: PathBuf,
}

impl Approvals {
    pub fn at(home: &Path) -> Self {
        Self {
            folder: home.join(FOLDER),
        }
    }

    fn path(&self, project: ProjectId) -> PathBuf {
        self.folder.join(format!("{project}.toml"))
    }

    pub fn load(&self, project: ProjectId) -> Result<Option<Gates>, ProjectError> {
        let path = self.path(project);
        let text = match fs::read_to_string(&path) {
            Ok(text) => text,
            Err(error) if error.kind() == ErrorKind::NotFound => return Ok(None),
            Err(source) => return Err(ProjectError::Unreadable { path, source }),
        };
        let gates: Gates = toml::from_str(&text).map_err(|error| ProjectError::Config {
            path: path.clone(),
            reason: error.message().to_owned(),
        })?;
        gates
            .validate()
            .map_err(|reason| ProjectError::Config { path, reason })?;
        Ok(Some(gates))
    }

    pub fn approve(&self, project: ProjectId, gates: &Gates) -> Result<(), ProjectError> {
        let path = self.path(project);
        gates.validate().map_err(|reason| ProjectError::Config {
            path: path.clone(),
            reason,
        })?;
        let text = toml::to_string_pretty(gates).map_err(|error| ProjectError::Config {
            path: path.clone(),
            reason: error.to_string(),
        })?;
        private_folder(&self.folder)
            .and_then(|()| replace_as(&path, text.as_bytes(), Some(0o600)))
            .map_err(|source| ProjectError::Unwritable { path, source })
    }

    pub fn revoke(&self, project: ProjectId) -> Result<(), ProjectError> {
        let path = self.path(project);
        match fs::remove_file(&path) {
            Ok(()) => Ok(()),
            Err(error) if error.kind() == ErrorKind::NotFound => Ok(()),
            Err(source) => Err(ProjectError::Unwritable { path, source }),
        }
    }
}
