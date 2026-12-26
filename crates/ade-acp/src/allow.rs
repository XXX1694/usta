use std::path::{Component, Path, PathBuf};

use ade_bridge::{COMMAND_IS_NOT_NAMED, ToolCall};
use ade_core::is_private;
use serde_json::{Value, json};

use crate::files::{is_plain_in, real, runs_later};
use crate::said::word;

const SHELL: &str = "Bash";
const READS: &str = "Read";
const FILES: [&str; 3] = ["Edit", "MultiEdit", "Write"];

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum What {
    Command(String),
    File(PathBuf),
    Read(PathBuf),
}

impl What {
    pub(crate) fn of(tool: &str, input: &Value) -> Option<Self> {
        if input.get(COMMAND_IS_NOT_NAMED).is_some() {
            return None;
        }
        let path = word(input, "file_path").map(PathBuf::from);
        match tool {
            READS => path.map(What::Read),
            tool if FILES.contains(&tool) => path.map(What::File),
            _ => word(input, "command").map(|command| What::Command(command.to_owned())),
        }
    }

    pub(crate) fn by(call: &ToolCall) -> Option<Self> {
        Self::of(&call.tool_name, &call.tool_input)
    }

    pub(crate) fn acts(&self) -> bool {
        !matches!(self, What::Read(_))
    }

    pub(crate) fn told(&self) -> String {
        match self {
            What::Command(command) => command.clone(),
            What::File(path) | What::Read(path) => path.to_string_lossy().into_owned(),
        }
    }
}

#[derive(Default)]
pub(crate) struct Yes {
    once: Vec<String>,
    changes: Vec<(PathBuf, String)>,
    commands: Vec<String>,
    folders: Vec<PathBuf>,
    read: Vec<(PathBuf, bool)>,
}

fn is_plain(path: &Path) -> bool {
    let climbs = |part: Component<'_>| matches!(part, Component::ParentDir | Component::CurDir);
    path.is_absolute() && !path.components().any(climbs)
}

fn folder_of<'a>(path: &'a Path, project: &Path) -> Option<&'a Path> {
    let inside = path.strip_prefix(project).unwrap_or(path);
    let is_special = runs_later(inside) || is_private(&path.to_string_lossy());
    let folder = path.parent().filter(|_| is_plain(path) && !is_special)?;
    (folder.components().count() > 2).then_some(folder)
}

fn rule(tool: &str, about: &str) -> Vec<Value> {
    vec![json!({
        "type": "addRules",
        "rules": [{ "toolName": tool, "ruleContent": about }],
        "behavior": "allow",
        "destination": "session",
    })]
}

pub(crate) fn lasting(what: Option<&What>, project: &Path) -> Vec<Value> {
    match what {
        Some(What::Command(command)) => rule(SHELL, command),
        Some(What::File(path)) => folder_of(path, project).map_or_else(Vec::new, |folder| {
            rule(FILES[0], &folder.join("**").to_string_lossy())
        }),
        Some(What::Read(path)) => {
            let path = path.to_string_lossy();
            match is_private(&path) {
                true => Vec::new(),
                false => rule(READS, &path),
            }
        }
        None => Vec::new(),
    }
}

pub(crate) async fn is_in_one_of(folders: &[PathBuf], path: &Path) -> bool {
    for folder in folders {
        if is_plain_in(path, folder).await {
            return true;
        }
    }
    false
}

impl Yes {
    pub(crate) fn is_given_once(&mut self, command: &str) {
        self.once.push(command.to_owned());
    }

    pub(crate) fn is_given_to_a_change(&mut self, path: PathBuf, becomes: String) {
        self.changes.push((path, becomes));
    }

    pub(crate) fn is_given_to_read(&mut self, place: PathBuf, for_good: bool) {
        self.read.push((place, for_good));
    }

    pub(crate) fn is_given_for_good(&mut self, what: &What, project: &Path) {
        match what {
            What::Command(command) => self.commands.push(command.clone()),
            What::File(path) => {
                let folder = folder_of(path, project);
                self.folders.extend(folder.map(Path::to_path_buf));
            }
            What::Read(_) => {}
        }
    }

    pub(crate) fn takes_once(&mut self, command: &str) -> bool {
        let at = self.once.iter().position(|known| known == command);
        at.map(|at| self.once.remove(at)).is_some()
    }

    pub(crate) fn takes_the_change(&mut self, path: &Path, becomes: &str) -> bool {
        let mut known = self.changes.iter();
        let at = known.position(|(known, text)| known == path && text == becomes);
        at.map(|at| self.changes.remove(at)).is_some()
    }

    pub(crate) fn folders(&self) -> Vec<PathBuf> {
        self.folders.clone()
    }

    pub(crate) fn places_to_read(&self) -> Vec<PathBuf> {
        self.read.iter().map(|(place, _)| place.clone()).collect()
    }

    pub(crate) fn lasts_for_the_command(&self, command: &str) -> bool {
        self.commands.iter().any(|known| known == command)
    }

    pub(crate) async fn lasts_for(&self, what: &What) -> bool {
        match what {
            What::Command(command) => self.lasts_for_the_command(command),
            What::File(path) => is_plain(path) && is_in_one_of(&self.folders, path).await,
            What::Read(path) => {
                let place = real(path).await;
                place.is_some_and(|place| self.places_to_read().contains(&place))
            }
        }
    }

    pub(crate) async fn lasting_of(&self, what: &[What]) -> Vec<What> {
        let mut lasting = Vec::new();
        for what in what {
            if self.lasts_for(what).await {
                lasting.push(what.clone());
            }
        }
        lasting
    }

    pub(crate) fn turn_is_over(&mut self) {
        self.once.clear();
        self.changes.clear();
        self.read.retain(|(_, for_good)| *for_good);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn runs(command: &str) -> What {
        What::Command(command.to_owned())
    }

    fn writes(path: impl Into<PathBuf>) -> What {
        What::File(path.into())
    }

    #[tokio::test]
    async fn a_yes_for_good_is_for_that_command_and_that_folder_only() {
        let room = tempfile::tempdir().unwrap();
        let harbor = room.path().canonicalize().unwrap().join("harbor");
        std::fs::create_dir_all(harbor.join("src")).unwrap();
        std::fs::create_dir(room.path().join("other")).unwrap();
        std::os::unix::fs::symlink(room.path().join("other"), harbor.join("src/link")).unwrap();
        let mut yes = Yes::default();
        yes.is_given_for_good(&runs("make test"), &harbor);
        yes.is_given_for_good(&writes(harbor.join("src/cart.rs")), &harbor);
        for known in [
            runs("make test"),
            writes(harbor.join("src/cart.rs")),
            writes(harbor.join("src/deep/a.rs")),
        ] {
            assert!(yes.lasts_for(&known).await, "{known:?}");
        }
        for other in [
            runs("make test; rm -rf ~"),
            runs("make"),
            writes(harbor.join("Cargo.toml")),
            writes(harbor.join("src/../../../etc/hosts")),
            writes(harbor.join("srcs/a")),
            writes(harbor.join("src/link/a")),
        ] {
            assert!(!yes.lasts_for(&other).await, "{other:?}");
        }
    }

    #[tokio::test]
    async fn a_yes_for_the_root_opens_nothing_that_runs_later_or_is_private() {
        let room = tempfile::tempdir().unwrap();
        let harbor = room.path().canonicalize().unwrap().join("harbor");
        std::fs::create_dir(&harbor).unwrap();
        let mut yes = Yes::default();
        yes.is_given_for_good(&writes(harbor.join("README.md")), &harbor);
        assert!(yes.lasts_for(&writes(harbor.join("notes.md"))).await);
        for special in [
            ".git/hooks/pre-commit",
            ".claude/settings.json",
            ".mcp.json",
            ".env",
        ] {
            let special = writes(harbor.join(special));
            assert!(!yes.lasts_for(&special).await, "{special:?}");
            assert_eq!(lasting(Some(&special), &harbor), Vec::<Value>::new());
            yes.is_given_for_good(&special, &harbor);
            assert!(!yes.lasts_for(&special).await, "{special:?}");
        }
    }

    #[test]
    fn a_yes_for_once_is_used_up() {
        let mut yes = Yes::default();
        yes.is_given_once("make");
        assert!(!yes.takes_once("make test"));
        assert!(yes.takes_once("make"));
        assert!(!yes.takes_once("make"));
        yes.is_given_once("make");
        yes.turn_is_over();
        assert!(!yes.takes_once("make"));
    }

    #[test]
    fn a_yes_to_a_change_is_for_that_text_only() {
        let mut yes = Yes::default();
        let config = Path::new("/work/harbor/.git/config");
        yes.is_given_to_a_change(config.to_owned(), "[core]\n".to_owned());
        assert!(!yes.takes_the_change(config, "[core]\n\tpager = sh\n"));
        assert!(!yes.takes_the_change(Path::new("/work/harbor/a"), "[core]\n"));
        assert!(yes.takes_the_change(config, "[core]\n"));
        assert!(!yes.takes_the_change(config, "[core]\n"));
    }

    #[test]
    fn nothing_lasting_is_offered_for_the_whole_disk() {
        let harbor = Path::new("/work/harbor");
        for wide in ["/hosts", "/Users/a"] {
            let told = lasting(Some(&writes(wide)), harbor);
            assert_eq!(told, Vec::<Value>::new());
        }
        assert_eq!(lasting(None, harbor), Vec::<Value>::new());
        let told = &lasting(Some(&writes("/work/harbor/src/a.rs")), harbor)[0];
        assert_eq!(told["rules"][0]["ruleContent"], "/work/harbor/src/**");
        assert_eq!(
            lasting(Some(&runs("make")), harbor)[0]["destination"],
            "session"
        );
        let key = What::Read("/Users/a/.ssh/id_ed25519".into());
        assert_eq!(lasting(Some(&key), harbor), Vec::<Value>::new());
    }

    #[test]
    fn a_command_nobody_named_is_nothing_to_say_yes_to_for_good() {
        let input = json!({ "command": "Update files", COMMAND_IS_NOT_NAMED: true });
        assert_eq!(What::of(SHELL, &input), None);
    }
}
