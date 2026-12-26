use std::collections::BTreeMap;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use crate::config::{CONFIG_FILE, Config};
use crate::error::ProjectError;
use crate::safe::{private_folder, replace_as};

const FILE: &str = "own-configs.json";
const FOR_THE_OWNER: u32 = 0o600;

type Texts = BTreeMap<String, String>;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OwnConfigs {
    home: PathBuf,
}

fn name_of(root: &Path) -> String {
    let whole = fs::canonicalize(root).unwrap_or_else(|_| root.to_path_buf());
    whole.to_string_lossy().into_owned()
}

fn root_of(file: &Path) -> Option<&Path> {
    let is_a_config = file.ends_with(CONFIG_FILE);
    file.ancestors().nth(2).filter(|_| is_a_config)
}

impl OwnConfigs {
    pub fn at(home: &Path) -> Self {
        Self {
            home: home.to_path_buf(),
        }
    }

    fn texts(&self) -> Texts {
        let written = fs::read(self.home.join(FILE)).ok();
        let texts = written.and_then(|whole| serde_json::from_slice(&whole).ok());
        texts.unwrap_or_default()
    }

    pub fn remember(&self, root: &Path, config: &Config) -> Result<(), ProjectError> {
        let path = self.home.join(FILE);
        let text = config.to_text().map_err(|reason| ProjectError::Config {
            path: Config::path(root),
            reason,
        })?;
        let mut texts = self.texts();
        texts.insert(name_of(root), text);
        let written = serde_json::to_vec_pretty(&texts).map_err(io::Error::from);
        written
            .and_then(|whole| {
                private_folder(&self.home)?;
                replace_as(&path, &whole, Some(FOR_THE_OWNER))
            })
            .map_err(|source| ProjectError::Unwritable { path, source })
    }

    pub fn wrote(&self, file: &Path) -> bool {
        let Some(root) = root_of(file) else {
            return false;
        };
        let texts = self.texts();
        let own = texts.get(&name_of(root));
        own.is_some_and(|own| fs::read_to_string(file).is_ok_and(|text| text == *own))
    }
}
