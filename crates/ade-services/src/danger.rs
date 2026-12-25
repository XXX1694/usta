use std::path::{Component, Path, PathBuf};

use serde_json::{Map, Value};

const SOCKET: &str = "docker.sock";
const HOST: &str = "host";
const SOCKET_OF_DOCKER: &str = "/var/run/docker.sock";
const SECRETS: &str = "secrets";
const HOOKS: [&str; 2] = ["post_start", "pre_stop"];
const GIVE_RIGHTS: [&str; 3] = ["cap_add", "devices", "device_cgroup_rules"];
const PROTECTS: [&str; 3] = [
    "no-new-privileges",
    "no-new-privileges:true",
    "no-new-privileges=true",
];
const NETWORK_OF_THE_HOST: &str = "network.host";
const OF_THE_HOST: [&str; 5] = ["pid", "ipc", "userns_mode", "uts", "cgroup"];

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Danger {
    ControlsDocker(PathBuf),
    HasFullRights,
    SeesOutside(PathBuf),
    SeesWhatSees(String),
    SharesTheNetwork,
    UsesTheKeys,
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
            files: [("configs", named("configs")), (SECRETS, named(SECRETS))],
        }
    }

    pub(crate) fn dangers_of(&self, service: &Value, unresolved: Option<&Value>) -> Vec<Danger> {
        let mut dangers: Vec<Danger> = Vec::new();
        let is_host = |name: &str| service.get(name).and_then(Value::as_str) == Some(HOST);
        let build = service.get("build");
        let hooks = HOOKS.iter().flat_map(|name| list(service, name));
        let has_more_rights = is_so(service, "privileged")
            || hooks.into_iter().any(|hook| is_so(hook, "privileged"))
            || GIVE_RIGHTS
                .iter()
                .any(|name| !list(service, name).is_empty())
            || OF_THE_HOST.iter().any(|name| is_host(name))
            || loosens(service)
            || build.is_some_and(is_built_with_rights);
        dangers.extend(has_more_rights.then_some(Danger::HasFullRights));
        let is_near = is_host("network_mode") || build.is_some_and(is_built_near);
        dangers.extend(is_near.then_some(Danger::SharesTheNetwork));
        let provider = service.get("provider").and_then(|it| it.get("type"));
        let provider = provider.and_then(Value::as_str);
        dangers.extend(provider.map(|program| Danger::RunsHere(program.to_owned())));
        if is_so(service, "use_api_socket") {
            dangers.push(Danger::ControlsDocker(PathBuf::from(SOCKET_OF_DOCKER)));
        }
        let from = list(service, "volumes_from")
            .iter()
            .filter_map(Value::as_str);
        dangers.extend(from.map(|name| Danger::SeesWhatSees(name.to_owned())));
        let keys = build.and_then(|build| build.get("ssh"));
        dangers.extend(keys.map(|_| Danger::UsesTheKeys));
        let folders = self.folders_of(service).into_iter();
        let folders = folders.chain(self.folders_of_the_build(build));
        let folders = folders.chain(unresolved.into_iter().flat_map(env_files));
        dangers.extend(folders.filter_map(|folder| {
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

    fn folders_of_the_build(&self, build: Option<&Value>) -> Vec<PathBuf> {
        let Some(build) = build else {
            return Vec::new();
        };
        let known = self.files.iter().find(|(kind, _)| *kind == SECRETS);
        let secrets = list(build, SECRETS).iter().filter_map(|used| {
            let known = known?.1?.get(text(used, "source")?)?;
            text(known, "file")
        });
        let contexts = build.get("additional_contexts").and_then(Value::as_object);
        let contexts = contexts.into_iter().flat_map(Map::values);
        let contexts = contexts.filter_map(Value::as_str);
        let places = text(build, "context").into_iter().chain(contexts);
        let places = places.filter(|place| place.starts_with('/'));
        places.chain(secrets).map(PathBuf::from).collect()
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

fn is_so(of: &Value, name: &str) -> bool {
    of.get(name) == Some(&Value::Bool(true))
}

fn loosens(service: &Value) -> bool {
    let options = list(service, "security_opt").iter();
    let mut options = options.filter_map(Value::as_str);
    options.any(|option| !PROTECTS.contains(&option))
}

fn rights_of_the_build(build: &Value) -> impl Iterator<Item = &str> {
    let rights = list(build, "entitlements").iter();
    rights.filter_map(Value::as_str)
}

fn is_built_with_rights(build: &Value) -> bool {
    let mut rights = rights_of_the_build(build);
    is_so(build, "privileged") || rights.any(|right| right != NETWORK_OF_THE_HOST)
}

fn is_built_near(build: &Value) -> bool {
    let mut rights = rights_of_the_build(build);
    text(build, "network") == Some(HOST) || rights.any(|right| right == NETWORK_OF_THE_HOST)
}

fn env_files(service: &Value) -> Vec<PathBuf> {
    let files = list(service, "env_file").iter();
    let paths = files.filter_map(|file| file.as_str().or_else(|| text(file, "path")));
    paths.map(PathBuf::from).collect()
}

fn list<'a>(of: &'a Value, name: &str) -> &'a [Value] {
    of.get(name)
        .and_then(Value::as_array)
        .map_or(&[], Vec::as_slice)
}

fn text<'a>(of: &'a Value, name: &str) -> Option<&'a str> {
    of.get(name).and_then(Value::as_str)
}
