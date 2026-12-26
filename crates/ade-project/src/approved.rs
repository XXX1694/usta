use std::collections::BTreeMap;
use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use ade_core::{Base, ProjectId};
use serde::{Deserialize, Serialize};

use crate::config::{Gates, Run};
use crate::error::ProjectError;
use crate::safe::{private_folder, replace_as};

const FOLDER: &str = "gates";
const RUN_FOLDER: &str = "runs";
const LEFT_FOLDER: &str = "files-left";
const SERVICES_FOLDER: &str = "services";
const BASES_FOLDER: &str = "bases";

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

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ApprovedServices {
    pub print: String,
    #[serde(default)]
    pub services: BTreeMap<String, String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Approvals {
    folder: PathBuf,
    runs: PathBuf,
    left: PathBuf,
    services: PathBuf,
    bases: PathBuf,
}

#[derive(Debug, Default, Serialize, Deserialize)]
struct ApprovedBases {
    #[serde(default)]
    bases: Vec<Base>,
}

impl Approvals {
    pub fn at(home: &Path) -> Self {
        Self {
            folder: home.join(FOLDER),
            runs: home.join(RUN_FOLDER),
            left: home.join(LEFT_FOLDER),
            services: home.join(SERVICES_FOLDER),
            bases: home.join(BASES_FOLDER),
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

    pub fn leaves_files(&self, project: ProjectId) -> bool {
        self.left.join(project.to_string()).exists()
    }

    pub fn leave_files(&self, project: ProjectId) -> Result<(), ProjectError> {
        let path = self.left.join(project.to_string());
        private_folder(&self.left)
            .and_then(|()| replace_as(&path, b"", Some(0o600)))
            .map_err(|source| ProjectError::Unwritable { path, source })
    }

    fn run_path(&self, project: ProjectId) -> PathBuf {
        self.runs.join(format!("{project}.toml"))
    }

    pub fn load_run(&self, project: ProjectId) -> Result<Option<Run>, ProjectError> {
        let path = self.run_path(project);
        let text = match fs::read_to_string(&path) {
            Ok(text) => text,
            Err(error) if error.kind() == ErrorKind::NotFound => return Ok(None),
            Err(source) => return Err(ProjectError::Unreadable { path, source }),
        };
        let run: Run = toml::from_str(&text).map_err(|error| ProjectError::Config {
            path: path.clone(),
            reason: error.message().to_owned(),
        })?;
        run.validate()
            .map_err(|reason| ProjectError::Config { path, reason })?;
        Ok(Some(run))
    }

    pub fn approve_run(&self, project: ProjectId, run: &Run) -> Result<(), ProjectError> {
        let path = self.run_path(project);
        let kept = Run {
            preview: None,
            ..run.clone()
        };
        kept.validate().map_err(|reason| ProjectError::Config {
            path: path.clone(),
            reason,
        })?;
        let text = toml::to_string_pretty(&kept).map_err(|error| ProjectError::Config {
            path: path.clone(),
            reason: error.to_string(),
        })?;
        private_folder(&self.runs)
            .and_then(|()| replace_as(&path, text.as_bytes(), Some(0o600)))
            .map_err(|source| ProjectError::Unwritable { path, source })
    }

    fn services_path(&self, project: ProjectId) -> PathBuf {
        self.services.join(format!("{project}.toml"))
    }

    pub fn load_services(
        &self,
        project: ProjectId,
    ) -> Result<Option<ApprovedServices>, ProjectError> {
        let path = self.services_path(project);
        let text = match fs::read_to_string(&path) {
            Ok(text) => text,
            Err(error) if error.kind() == ErrorKind::NotFound => return Ok(None),
            Err(source) => return Err(ProjectError::Unreadable { path, source }),
        };
        match toml::from_str(&text) {
            Ok(approved) => Ok(Some(approved)),
            Err(error) => Err(ProjectError::Config {
                path,
                reason: error.message().to_owned(),
            }),
        }
    }

    pub fn approve_services(
        &self,
        project: ProjectId,
        services: &ApprovedServices,
    ) -> Result<(), ProjectError> {
        let path = self.services_path(project);
        let text = toml::to_string_pretty(services).map_err(|error| ProjectError::Config {
            path: path.clone(),
            reason: error.to_string(),
        })?;
        private_folder(&self.services)
            .and_then(|()| replace_as(&path, text.as_bytes(), Some(0o600)))
            .map_err(|source| ProjectError::Unwritable { path, source })
    }

    pub fn load_bases(&self, project: ProjectId) -> Result<Vec<Base>, ProjectError> {
        let path = self.bases.join(format!("{project}.toml"));
        let text = match fs::read_to_string(&path) {
            Ok(text) => text,
            Err(error) if error.kind() == ErrorKind::NotFound => return Ok(Vec::new()),
            Err(source) => return Err(ProjectError::Unreadable { path, source }),
        };
        match toml::from_str::<ApprovedBases>(&text) {
            Ok(approved) => Ok(approved.bases),
            Err(error) => Err(ProjectError::Config {
                path,
                reason: error.message().to_owned(),
            }),
        }
    }

    pub fn approve_bases(&self, project: ProjectId, bases: &[Base]) -> Result<(), ProjectError> {
        let path = self.bases.join(format!("{project}.toml"));
        let approved = ApprovedBases {
            bases: bases.to_vec(),
        };
        let text = toml::to_string_pretty(&approved).map_err(|error| ProjectError::Config {
            path: path.clone(),
            reason: error.to_string(),
        })?;
        private_folder(&self.bases)
            .and_then(|()| replace_as(&path, text.as_bytes(), Some(0o600)))
            .map_err(|source| ProjectError::Unwritable { path, source })
    }
}
