use std::path::{Component, Path, PathBuf};

use ade_bridge::ToolCall;
use serde_json::{Value, json};

use crate::said::word;

const SHELL: &str = "Bash";
const FILES: [&str; 3] = ["Edit", "MultiEdit", "Write"];

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum What {
    Command(String),
    File(PathBuf),
}

impl What {
    pub(crate) fn of(tool: &str, input: &Value) -> Option<Self> {
        if FILES.contains(&tool) {
            return word(input, "file_path").map(|path| What::File(path.into()));
        }
        word(input, "command").map(|command| What::Command(command.to_owned()))
    }

    pub(crate) fn by(call: &ToolCall) -> Option<Self> {
        Self::of(&call.tool_name, &call.tool_input)
    }

    pub(crate) fn told(&self) -> String {
        match self {
            What::Command(command) => command.clone(),
            What::File(path) => path.to_string_lossy().into_owned(),
        }
    }
}

#[derive(Default)]
pub(crate) struct Yes {
    once: Vec<What>,
    commands: Vec<String>,
    folders: Vec<PathBuf>,
}

fn is_plain(path: &Path) -> bool {
    let climbs = |part: Component<'_>| matches!(part, Component::ParentDir | Component::CurDir);
    path.is_absolute() && !path.components().any(climbs)
}

fn folder_of(path: &Path) -> Option<&Path> {
    let folder = path.parent().filter(|_| is_plain(path))?;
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

pub(crate) fn lasting(what: Option<&What>) -> Vec<Value> {
    match what {
        Some(What::Command(command)) => rule(SHELL, command),
        Some(What::File(path)) => folder_of(path).map_or_else(Vec::new, |folder| {
            rule(FILES[0], &folder.join("**").to_string_lossy())
        }),
        None => Vec::new(),
    }
}

impl Yes {
    pub(crate) fn is_given_once(&mut self, what: What) {
        self.once.push(what);
    }

    pub(crate) fn is_given_for_good(&mut self, what: &What) {
        match what {
            What::Command(command) => self.commands.push(command.clone()),
            What::File(path) => self.folders.extend(folder_of(path).map(Path::to_path_buf)),
        }
    }

    pub(crate) fn takes_once(&mut self, what: &What) -> bool {
        let at = self.once.iter().position(|known| known == what);
        at.map(|at| self.once.remove(at)).is_some()
    }

    pub(crate) fn was_given_once(&self, what: &What) -> bool {
        self.once.contains(what)
    }

    pub(crate) fn lasts_for(&self, what: &What) -> bool {
        match what {
            What::Command(command) => self.commands.contains(command),
            What::File(path) => {
                is_plain(path) && self.folders.iter().any(|folder| path.starts_with(folder))
            }
        }
    }

    pub(crate) fn turn_is_over(&mut self) {
        self.once.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn runs(command: &str) -> What {
        What::Command(command.to_owned())
    }

    fn writes(path: &str) -> What {
        What::File(path.into())
    }

    #[test]
    fn a_yes_for_good_is_for_that_command_and_that_folder_only() {
        let mut yes = Yes::default();
        yes.is_given_for_good(&runs("make test"));
        yes.is_given_for_good(&writes("/work/harbor/src/cart.rs"));
        for known in [
            runs("make test"),
            writes("/work/harbor/src/cart.rs"),
            writes("/work/harbor/src/deep/a.rs"),
        ] {
            assert!(yes.lasts_for(&known), "{known:?}");
        }
        for other in [
            runs("make test; rm -rf ~"),
            runs("make"),
            writes("/work/harbor/Cargo.toml"),
            writes("/work/harbor/src/../../../etc/hosts"),
            writes("/work/harbor/srcs/a"),
        ] {
            assert!(!yes.lasts_for(&other), "{other:?}");
        }
    }

    #[test]
    fn a_yes_for_once_is_used_up() {
        let mut yes = Yes::default();
        yes.is_given_once(runs("make"));
        assert!(!yes.takes_once(&runs("make test")));
        assert!(yes.takes_once(&runs("make")));
        assert!(!yes.takes_once(&runs("make")));
        yes.is_given_once(runs("make"));
        yes.turn_is_over();
        assert!(!yes.takes_once(&runs("make")));
    }

    #[test]
    fn nothing_lasting_is_offered_for_the_whole_disk() {
        assert_eq!(lasting(Some(&writes("/hosts"))), Vec::<Value>::new());
        assert_eq!(lasting(Some(&writes("/Users/a"))), Vec::<Value>::new());
        assert_eq!(lasting(None), Vec::<Value>::new());
        let told = &lasting(Some(&writes("/work/harbor/src/a.rs")))[0];
        assert_eq!(told["rules"][0]["ruleContent"], "/work/harbor/src/**");
        assert_eq!(lasting(Some(&runs("make")))[0]["destination"], "session");
    }
}
