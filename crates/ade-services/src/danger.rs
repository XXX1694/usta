use std::path::{Component, Path, PathBuf};

use serde_json::{Map, Value};

const SOCKET: &str = "docker.sock";
const HOST: &str = "host";

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Danger {
    ControlsDocker(PathBuf),
    HasFullRights,
    SeesOutside(PathBuf),
    SharesTheNetwork,
    RunsHere(String),
}

pub(crate) struct Shared<'a> {
    root: &'a Path,
    volumes: Option<&'a Map<String, Value>>,
    files: [(&'static str, Option<&'a Map<String, Value>>); 2],
}

impl<'a> Shared<'a> {
    pub(crate) fn of(root: &'a Path, whole: &'a Value) -> Self {
        let named = |name: &str| whole.get(name).and_then(Value::as_object);
        Self {
            root,
            volumes: named("volumes"),
            files: [("configs", named("configs")), ("secrets", named("secrets"))],
        }
    }

    pub(crate) fn dangers_of(&self, service: &Value) -> Vec<Danger> {
        let mut dangers: Vec<Danger> = Vec::new();
        let is_host = |name: &str| service.get(name).and_then(Value::as_str) == Some(HOST);
        let has_more_rights = service.get("privileged") == Some(&Value::Bool(true))
            || !list(service, "cap_add").is_empty()
            || !list(service, "devices").is_empty()
            || is_host("pid");
        dangers.extend(has_more_rights.then_some(Danger::HasFullRights));
        dangers.extend(is_host("network_mode").then_some(Danger::SharesTheNetwork));
        let provider = service.get("provider").and_then(|it| it.get("type"));
        let provider = provider.and_then(Value::as_str);
        dangers.extend(provider.map(|program| Danger::RunsHere(program.to_owned())));
        dangers.extend(self.folders_of(service).into_iter().filter_map(|folder| {
            let is_the_socket = folder.file_name().is_some_and(|name| name == SOCKET);
            match is_the_socket {
                true => Some(Danger::ControlsDocker(folder)),
                false => self
                    .is_outside(&folder)
                    .then_some(Danger::SeesOutside(folder)),
            }
        }));
        dangers.sort();
        dangers.dedup();
        dangers
    }

    fn folders_of(&self, service: &Value) -> Vec<PathBuf> {
        let mounts = list(service, "volumes").iter().filter_map(|mount| {
            let source = text(mount, "source")?;
            match text(mount, "type")? {
                "bind" => Some(source),
                "volume" => self.device_of(source),
                _ => None,
            }
        });
        let files = self.files.iter().flat_map(|(kind, known)| {
            list(service, kind).iter().filter_map(move |used| {
                let known = known.as_ref()?.get(text(used, "source")?)?;
                text(known, "file")
            })
        });
        mounts.chain(files).map(PathBuf::from).collect()
    }

    fn device_of(&self, volume: &str) -> Option<&'a str> {
        let options = self.volumes?.get(volume)?.get("driver_opts")?;
        text(options, "device").filter(|device| device.starts_with('/'))
    }

    fn is_outside(&self, folder: &Path) -> bool {
        let climbs = folder.components().any(|part| part == Component::ParentDir);
        let folder = folder.canonicalize().unwrap_or_else(|_| folder.to_owned());
        climbs || !folder.starts_with(self.root)
    }
}

fn list<'a>(of: &'a Value, name: &str) -> &'a [Value] {
    of.get(name)
        .and_then(Value::as_array)
        .map_or(&[], Vec::as_slice)
}

fn text<'a>(of: &'a Value, name: &str) -> Option<&'a str> {
    of.get(name).and_then(Value::as_str)
}
