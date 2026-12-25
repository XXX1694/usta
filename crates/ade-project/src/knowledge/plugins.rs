use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use serde_json::{Map, Value};

use super::places::{Places, real};
use super::settings::{Settings, State, object_in};

const INSTALLED: &str = "plugins/installed_plugins.json";
const MANIFEST: &str = ".claude-plugin/plugin.json";
const SKILLS: &str = "skills";
const BESIDE_THE_SKILLS: &str = "skills-dir";

#[derive(Clone, Debug)]
pub struct Plugin {
    pub name: String,
    pub folder: PathBuf,
    pub manifest: Map<String, Value>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Unread;

pub fn plugins(places: &Places, settings: &Settings, state: &State) -> Result<Vec<Plugin>, Unread> {
    let installed = installed(places)?;
    let chosen = settings.pairs("enabledPlugins");
    let mut found = Vec::new();
    for (id, installs) in &installed {
        let Some(folder) = installed_here(installs, places) else {
            continue;
        };
        let manifest = object_in(&folder.join(MANIFEST));
        let manifest = manifest.ok().flatten().unwrap_or_default();
        let starts_on = || manifest.get("defaultEnabled").and_then(Value::as_bool);
        let is_on = chosen
            .get(id.as_str())
            .map_or_else(|| starts_on().unwrap_or(true), |value| is_on(value));
        if is_on {
            found.push(Plugin {
                name: name_of(id, &manifest),
                folder,
                manifest,
            });
        }
    }
    for folder in beside_the_skills(places, state) {
        let Ok(Some(manifest)) = object_in(&folder.join(MANIFEST)) else {
            continue;
        };
        let named = folder.file_name().map(|name| name.to_string_lossy());
        let name = name_of(&named.unwrap_or_default(), &manifest);
        let id = format!("{name}@{BESIDE_THE_SKILLS}");
        let starts_on = manifest.get("defaultEnabled").and_then(Value::as_bool);
        let is_on = chosen
            .get(id.as_str())
            .map_or(starts_on.unwrap_or(true), |value| is_on(value));
        if is_on && !found.iter().any(|known| known.name == name) {
            found.push(Plugin {
                name,
                folder,
                manifest,
            });
        }
    }
    found.sort_by(|left, right| left.name.cmp(&right.name));
    Ok(found)
}

fn installed(places: &Places) -> Result<Map<String, Value>, Unread> {
    let text = match fs::read_to_string(places.config.join(INSTALLED)) {
        Ok(text) => text,
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(Map::new()),
        Err(_) => return Err(Unread),
    };
    let mut kept: Value = serde_json::from_str(&text).map_err(|_| Unread)?;
    match kept.get_mut("plugins").map(Value::take) {
        Some(Value::Object(installed)) => Ok(installed),
        _ => Err(Unread),
    }
}

fn beside_the_skills(places: &Places, state: &State) -> Vec<PathBuf> {
    let shared = places.folder.join(".claude").join(SKILLS);
    let shared = Some(shared).filter(|_| state.is_trusted());
    let mut folders: Vec<PathBuf> = std::iter::once(places.config.join(SKILLS))
        .chain(shared)
        .filter_map(|folder| fs::read_dir(folder).ok())
        .flatten()
        .flatten()
        .map(|entry| entry.path())
        .collect();
    folders.sort_unstable();
    folders
}

fn is_on(value: &Value) -> bool {
    !matches!(value, Value::Bool(false) | Value::Null)
}

fn name_of(id: &str, manifest: &Map<String, Value>) -> String {
    let given = manifest.get("name").and_then(Value::as_str);
    given
        .unwrap_or_else(|| id.split('@').next().unwrap_or(id))
        .to_owned()
}

fn installed_here(installs: &Value, places: &Places) -> Option<PathBuf> {
    let one = std::slice::from_ref(installs);
    let installs = installs.as_array().map_or(one, Vec::as_slice);
    let text = |install: &Value, key: &str| Some(install.get(key)?.as_str()?.to_owned());
    let folder = |install: &Value| text(install, "installPath").map(PathBuf::from);
    let is_of_this_project = |install: &&Value| {
        text(install, "projectPath").is_some_and(|path| {
            let path = real(Path::new(&path));
            [&places.folder, &places.root, &places.main].contains(&&path)
        })
    };
    let is_everywhere =
        |install: &&Value| !matches!(text(install, "scope").as_deref(), Some("project" | "local"));
    installs
        .iter()
        .find(is_of_this_project)
        .or_else(|| installs.iter().find(is_everywhere))
        .and_then(folder)
}

impl Plugin {
    pub fn paths(&self, key: &str) -> Option<Vec<PathBuf>> {
        let said = self.manifest.get(key)?;
        let paths = match said {
            Value::String(path) => vec![path.as_str()],
            Value::Array(paths) => paths.iter().filter_map(Value::as_str).collect(),
            _ => Vec::new(),
        };
        Some(
            paths
                .into_iter()
                .filter_map(|path| self.inside(path))
                .collect(),
        )
    }

    pub fn written_out(&self, key: &str) -> Vec<&Map<String, Value>> {
        match self.manifest.get(key) {
            Some(Value::Object(said)) => vec![said],
            Some(Value::Array(said)) => said.iter().filter_map(Value::as_object).collect(),
            _ => Vec::new(),
        }
    }

    fn inside(&self, path: &str) -> Option<PathBuf> {
        let target = real(&self.folder.join(path.trim_start_matches("./")));
        target.starts_with(real(&self.folder)).then_some(target)
    }
}
