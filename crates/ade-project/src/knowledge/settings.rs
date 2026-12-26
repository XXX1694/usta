use std::collections::BTreeMap;
use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use globset::{Glob, GlobSet, GlobSetBuilder};
use serde_json::{Map, Value};

use super::places::{Places, real};
use super::source::Owner;

const FILE: &str = "settings.json";
const LOCAL: &str = "settings.local.json";
const MANAGED: &str = "managed-settings.json";
const MANAGED_PARTS: &str = "managed-settings.d";
const INSTRUCTIONS: [&str; 2] = ["cc-plugin-agents-md@builtin", "agents-md@builtin"];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Instructions {
    ClaudeOrAgents,
    ClaudeAndAgents,
    ClaudeOnly,
    ManagedOnly,
}

#[derive(Clone, Debug)]
pub struct Layer {
    pub owner: Owner,
    pub file: PathBuf,
    pub said: Map<String, Value>,
}

#[derive(Clone, Debug, Default)]
pub struct Settings {
    pub layers: Vec<Layer>,
    pub unreadable: Vec<PathBuf>,
}

impl Settings {
    pub fn read(places: &Places) -> Self {
        let mut settings = Self::default();
        let ours = places.root.join(".claude");
        settings.add(Owner::Mine, places.config.join(FILE));
        settings.add(Owner::Project, ours.join(FILE));
        if places.main != places.root {
            settings.add(Owner::MineHere, places.main.join(".claude").join(LOCAL));
        }
        settings.add(Owner::MineHere, ours.join(LOCAL));
        settings.add(Owner::Organization, places.organization.join(MANAGED));
        let parts = fs::read_dir(places.organization.join(MANAGED_PARTS));
        let mut parts: Vec<PathBuf> = parts
            .into_iter()
            .flatten()
            .flatten()
            .map(|entry| entry.path())
            .filter(|path| path.extension().is_some_and(|kind| kind == "json"))
            .collect();
        parts.sort_unstable();
        for part in parts {
            settings.add(Owner::Organization, part);
        }
        settings
    }

    fn add(&mut self, owner: Owner, file: PathBuf) {
        if self.layers.iter().any(|layer| layer.file == file) {
            return;
        }
        match object_in(&file) {
            Ok(Some(said)) => self.layers.push(Layer { owner, file, said }),
            Ok(None) => {}
            Err(()) => self.unreadable.push(file),
        }
    }

    pub fn last(&self, key: &str) -> Option<&Value> {
        self.layers
            .iter()
            .rev()
            .find_map(|layer| layer.said.get(key))
    }

    pub fn words(&self, key: &str) -> Vec<&str> {
        self.layers
            .iter()
            .filter_map(|layer| layer.said.get(key)?.as_array())
            .flatten()
            .filter_map(Value::as_str)
            .collect()
    }

    pub fn pairs(&self, key: &str) -> BTreeMap<&str, &Value> {
        self.layers
            .iter()
            .filter_map(|layer| layer.said.get(key)?.as_object())
            .flatten()
            .map(|(name, value)| (name.as_str(), value))
            .collect()
    }

    pub fn instructions(&self) -> Instructions {
        let chosen = self
            .layers
            .iter()
            .rev()
            .filter(|layer| matches!(layer.owner, Owner::Mine | Owner::Organization))
            .filter_map(|layer| layer.said.get("pluginConfigs"))
            .find_map(|configs| {
                INSTRUCTIONS
                    .iter()
                    .find_map(|id| configs.get(id)?.get("options")?.get("instructionFiles"))
            })
            .and_then(Value::as_str);
        match chosen {
            Some("claude-md-and-agents-md") => Instructions::ClaudeAndAgents,
            Some("claude-md") => Instructions::ClaudeOnly,
            Some("managed-only") => Instructions::ManagedOnly,
            _ => Instructions::ClaudeOrAgents,
        }
    }

    pub fn excludes(&self) -> Excludes {
        Excludes::new(&self.words("claudeMdExcludes"))
    }
}

pub fn object_in(file: &Path) -> Result<Option<Map<String, Value>>, ()> {
    let text = match fs::read_to_string(file) {
        Ok(text) => text,
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(None),
        Err(_) => return Err(()),
    };
    match serde_json::from_str(text.trim_start_matches('\u{feff}')) {
        Ok(Value::Object(said)) => Ok(Some(said)),
        _ if text.trim().is_empty() => Ok(None),
        _ => Err(()),
    }
}

pub struct Excludes {
    globs: GlobSet,
    exact: Vec<PathBuf>,
}

impl Excludes {
    fn new(patterns: &[&str]) -> Self {
        let mut globs = GlobSetBuilder::new();
        for glob in patterns.iter().filter_map(|text| Glob::new(text).ok()) {
            globs.add(glob);
        }
        Self {
            globs: globs.build().unwrap_or_default(),
            exact: patterns.iter().map(PathBuf::from).collect(),
        }
    }

    pub fn covers(&self, file: &Path) -> bool {
        let target = real(file);
        [file, target.as_path()]
            .into_iter()
            .any(|path| self.globs.is_match(path) || self.exact.iter().any(|exact| exact == path))
    }
}

#[derive(Clone, Debug, Default)]
pub struct State {
    all: Map<String, Value>,
    here: Vec<Value>,
    above: Vec<Value>,
}

impl State {
    pub fn read(places: &Places) -> Self {
        let all = object_in(&places.state).ok().flatten().unwrap_or_default();
        let known = |folder: &Path| {
            all.get("projects")?
                .get(folder.to_string_lossy().as_ref())
                .cloned()
        };
        let mut folders = vec![places.folder.as_path()];
        for folder in [places.root.as_path(), places.main.as_path()] {
            if !folders.contains(&folder) {
                folders.push(folder);
            }
        }
        let here = folders.into_iter().filter_map(known).collect();
        let is_a_repository = places.root.join(".git").exists();
        let above = match is_a_repository {
            true => Vec::new(),
            false => places.folder.ancestors().filter_map(known).collect(),
        };
        Self { all, here, above }
    }

    pub fn is_trusted(&self) -> bool {
        let mut known = self.here.iter().chain(&self.above);
        known.any(|folder| is_yes(folder, "hasTrustDialogAccepted"))
    }

    pub fn lets_files_from_outside(&self) -> bool {
        let mut known = self.here.iter();
        known.any(|folder| is_yes(folder, "hasClaudeMdExternalIncludesApproved"))
    }

    pub fn servers_of_mine(&self) -> Option<&Value> {
        self.all.get("mcpServers")
    }

    pub fn servers_here(&self) -> impl Iterator<Item = &Value> {
        self.here
            .iter()
            .filter_map(|folder| folder.get("mcpServers"))
    }

    pub fn names(&self, key: &str) -> Vec<&str> {
        self.here
            .iter()
            .filter_map(|folder| folder.get(key)?.as_array())
            .flatten()
            .filter_map(Value::as_str)
            .collect()
    }
}

fn is_yes(folder: &Value, key: &str) -> bool {
    folder.get(key).and_then(Value::as_bool) == Some(true)
}
