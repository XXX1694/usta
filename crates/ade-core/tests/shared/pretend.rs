use std::fs;
use std::path::{Path, PathBuf};
use std::time::Duration;

use crate::script::script;

const WORD_ENDS: char = '\u{1f}';
const CALL_BEGINS: char = '\u{1e}';
const UNKNOWN: i32 = 97;
const NEVER: [&str; 6] = [
    "--show-token",
    "--admin",
    "--auto",
    "--delete-branch",
    "prune",
    "inspect",
];
const NEVER_TOGETHER: [[&str; 2]; 4] = [
    ["auth", "token"],
    ["compose", "down"],
    ["compose", "rm"],
    ["volume", "rm"],
];
const HARMLESS_CONFIG: [&str; 3] = ["--services", "--hash", "--format"];

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Called {
    pub name: String,
    pub args: Vec<String>,
}

impl Called {
    pub fn line(&self) -> String {
        format!("{} {}", self.name, self.args.join(" "))
    }

    pub fn is_forbidden(&self) -> bool {
        let has = |word: &str| self.args.iter().any(|arg| arg == word);
        let tells_passwords =
            has("compose") && has("config") && !HARMLESS_CONFIG.iter().any(|flag| has(flag));
        let together = self
            .args
            .windows(2)
            .any(|pair| NEVER_TOGETHER.iter().any(|never| pair == never));
        tells_passwords || together || NEVER.iter().any(|word| has(word))
    }
}

pub struct Pretend {
    room: PathBuf,
}

impl Pretend {
    pub fn within(folder: &Path) -> Self {
        let room = folder.join("pretend");
        fs::create_dir_all(room.join("turns")).unwrap();
        Self { room }
    }

    pub fn tool(&self, name: &str) -> Tool {
        Tool {
            name: name.to_owned(),
            room: self.room.clone(),
            rules: Vec::new(),
        }
    }

    pub fn calls(&self) -> Vec<Called> {
        let calls = self.every_call();
        for call in &calls {
            assert!(!call.is_forbidden(), "never ask so: {}", call.line());
        }
        calls
    }

    pub fn lines(&self) -> Vec<String> {
        self.calls().iter().map(Called::line).collect()
    }

    fn every_call(&self) -> Vec<Called> {
        let told = fs::read_to_string(self.room.join("calls")).unwrap_or_default();
        told.split(CALL_BEGINS)
            .filter_map(|call| {
                let mut words = call.split_terminator(WORD_ENDS).map(str::to_owned);
                let name = words.next().filter(|name| !name.is_empty())?;
                let args = words.collect();
                Some(Called { name, args })
            })
            .collect()
    }
}

impl Drop for Pretend {
    fn drop(&mut self) {
        if !std::thread::panicking() {
            self.calls();
        }
    }
}

#[derive(Clone, Debug)]
pub struct Says {
    does: String,
}

impl Says {
    pub fn does(script: &str) -> Self {
        Self {
            does: script.to_owned(),
        }
    }

    pub fn printed(text: &str) -> Self {
        Self::does(&format!("printf %s {}", quoted(text)))
    }

    pub fn failed(code: i32, complaint: &str) -> Self {
        Self::does(&format!("printf %s {} >&2\nexit {code}", quoted(complaint)))
    }

    pub fn silent() -> Self {
        Self::does(":")
    }

    pub fn hangs() -> Self {
        Self::does("sleep 600 &\nsleep 600")
    }

    pub fn floods() -> Self {
        Self::does("exec yes 'one more line of a log that never ends'")
    }

    pub fn after(self, wait: Duration) -> Self {
        Self::does(&format!("sleep {}\n{}", wait.as_secs_f64(), self.does))
    }
}

pub struct Tool {
    name: String,
    room: PathBuf,
    rules: Vec<(Vec<String>, Vec<Says>)>,
}

impl Tool {
    pub fn on(mut self, begins: &[&str], says: Says) -> Self {
        let begins = begins.iter().map(|word| (*word).to_owned()).collect();
        self.rules.push((begins, vec![says]));
        self
    }

    pub fn then(mut self, says: Says) -> Self {
        self.rules
            .last_mut()
            .expect("the first answer comes by `on`")
            .1
            .push(says);
        self
    }

    pub fn ready(self) -> PathBuf {
        let path = self.room.join("bin").join(&self.name);
        let calls = quoted(&self.room.join("calls").to_string_lossy());
        let mut does = format!(
            "printf '%s{WORD_ENDS}' {} \"$@\" >> {calls}\n",
            quoted(&format!("{CALL_BEGINS}{}", self.name))
        );
        for (number, (begins, answers)) in self.rules.iter().enumerate() {
            does.push_str(&self.rule(number, begins, answers));
        }
        does.push_str(&format!(
            "echo \"nobody said what {} answers to: $*\" >&2\nexit {UNKNOWN}",
            self.name
        ));
        script(&path, &does);
        path
    }

    fn rule(&self, number: usize, begins: &[String], answers: &[Says]) -> String {
        let mut asks = vec![format!("[ $# -ge {} ]", begins.len())];
        for (at, word) in begins.iter().enumerate() {
            asks.push(format!("[ \"${{{}}}\" = {} ]", at + 1, quoted(word)));
        }
        let turn = format!("turns/{}-{number}-", self.name);
        let turn = quoted(&self.room.join(turn).to_string_lossy());
        let mut says = String::new();
        for (at, answer) in answers.iter().enumerate() {
            says.push_str(&format!("{})\n{}\n;;\n", at + 1, answer.does));
        }
        format!(
            "if {}; then\nturn=1\n\
             while [ $turn -lt {} ] && ! mkdir {turn}$turn 2>/dev/null; do turn=$((turn + 1)); done\n\
             case $turn in\n{says}esac\nexit\nfi\n",
            asks.join(" && "),
            answers.len()
        )
    }
}

fn quoted(text: &str) -> String {
    format!("'{}'", text.replace('\'', r"'\''"))
}
