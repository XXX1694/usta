#![allow(dead_code)]

pub mod emulator;
pub mod peer;
pub mod proto;
pub mod stream;
pub mod watching;

use std::fs;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::os::unix::fs::{PermissionsExt, symlink};
use std::path::{Path, PathBuf};
use std::process::{self, Command, Stdio};
use std::sync::OnceLock;
use std::thread;
use std::time::{Duration, Instant};

use ade_devices::Program;
use tempfile::TempDir;

pub const PNG: &[u8] = b"\x89PNG\r\n\x1a\n\x00\x00\x00\rIHDR\x00\x01\xfe\xff\x00 pixels";

const LOG_PATIENCE: Duration = Duration::from_secs(5);
const LOG_POLL: Duration = Duration::from_millis(10);
const SHARED_FOLDER: &str = env!("CARGO_TARGET_TMPDIR");

const LAUNCHER: &str = r#"#!/bin/sh
here="$0.replies"
line=
for word in "$@"; do
  case "$word" in
    *' '*|'') word="<$word>" ;;
  esac
  line="${line:+$line }$word"
done
printf '%s\n' "$line" >> "$here/log"
last=
for last in "$@"; do :; done
turn() {
  count=0
  [ -f "$here/$1.count" ] && count=$(cat "$here/$1.count")
  echo $((count + 1)) > "$here/$1.count"
  [ "$count" -lt "$2" ] || count=$(($2 - 1))
  step="$here/$1.$count"
  [ -n "$4" ] && cat >> "$here/heard"
  [ -f "$step.wait" ] && sleep "$(cat "$step.wait")"
  if [ -n "$3" ]; then cat "$step.out" > "$3"; else cat "$step.out"; fi
  cat "$step.err" >&2
  exit "$(cat "$step.status")"
}
. "$here/rules"
exit 0
"#;

static LAUNCHER_FILE: OnceLock<PathBuf> = OnceLock::new();

pub struct Stage {
    folder: TempDir,
}

impl Stage {
    pub fn open() -> Stage {
        Stage {
            folder: tempfile::tempdir().expect("a temporary folder"),
        }
    }

    pub fn path(&self) -> &Path {
        self.folder.path()
    }

    pub fn fake(&self, relative: &str) -> Script {
        Script {
            program: self.path().join(relative),
            rules: Vec::new(),
        }
    }
}

#[derive(Clone)]
pub struct Turn {
    out: Vec<u8>,
    err: String,
    status: i32,
    wait: Option<u32>,
}

impl Turn {
    pub fn failing(self) -> Turn {
        Turn { status: 1, ..self }
    }
}

pub fn says(text: &str) -> Turn {
    prints(text.as_bytes())
}

pub fn prints(bytes: &[u8]) -> Turn {
    Turn {
        out: bytes.to_vec(),
        err: String::new(),
        status: 0,
        wait: None,
    }
}

pub fn mutters(text: &str) -> Turn {
    Turn {
        out: Vec::new(),
        err: text.to_owned(),
        status: 0,
        wait: None,
    }
}

pub fn stalls(seconds: u32) -> Turn {
    Turn {
        wait: Some(seconds),
        ..prints(&[])
    }
}

pub fn fails(complaint: &str) -> Turn {
    Turn {
        out: Vec::new(),
        err: complaint.to_owned(),
        status: 1,
        wait: None,
    }
}

struct Rule {
    pattern: String,
    open_ended: bool,
    saves: bool,
    listens: bool,
    turns: Vec<Turn>,
}

pub struct Script {
    program: PathBuf,
    rules: Vec<Rule>,
}

impl Script {
    pub fn on(self, line: &str, turn: Turn) -> Script {
        self.in_turns(line, &[turn])
    }

    pub fn in_turns(mut self, line: &str, turns: &[Turn]) -> Script {
        self.rules.push(Rule {
            pattern: line.to_owned(),
            open_ended: false,
            saves: false,
            listens: false,
            turns: turns.to_vec(),
        });
        self
    }

    pub fn starting(mut self, line_start: &str, turn: Turn) -> Script {
        self.rules.push(Rule {
            pattern: line_start.to_owned(),
            open_ended: true,
            saves: false,
            listens: false,
            turns: vec![turn],
        });
        self
    }

    pub fn saving(mut self, line_start: &str, bytes: &[u8]) -> Script {
        self.rules.push(Rule {
            pattern: line_start.to_owned(),
            open_ended: true,
            saves: true,
            listens: false,
            turns: vec![prints(bytes)],
        });
        self
    }

    pub fn hearing(mut self, line: &str, turn: Turn) -> Script {
        self.rules.push(Rule {
            pattern: line.to_owned(),
            open_ended: false,
            saves: false,
            listens: true,
            turns: vec![turn],
        });
        self
    }

    pub fn build(self) -> Fake {
        let home = replies_folder(&self.program);
        fs::create_dir_all(&home).expect("a folder for the replies");
        let arms: Vec<String> = self
            .rules
            .iter()
            .enumerate()
            .map(|(number, rule)| rule.written(&home, number))
            .collect();
        let rules = format!("case \"$line\" in\n{}\nesac\n", arms.join("\n"));
        fs::write(home.join("rules"), rules).expect("the rules of the fake program");
        symlink(launcher(), &self.program).expect("the fake program");
        Fake {
            log: home.join("log"),
            heard: home.join("heard"),
            program: self.program,
        }
    }
}

impl Rule {
    fn written(&self, home: &Path, number: usize) -> String {
        for (step, turn) in self.turns.iter().enumerate() {
            let file = |kind: &str| home.join(format!("{number}.{step}.{kind}"));
            fs::write(file("out"), &turn.out).expect("a reply");
            fs::write(file("err"), &turn.err).expect("a complaint");
            fs::write(file("status"), turn.status.to_string()).expect("a status");
            if let Some(seconds) = turn.wait {
                fs::write(file("wait"), seconds.to_string()).expect("a wait");
            }
        }
        let tail = if self.open_ended { "*" } else { "" };
        let target = if self.saves { "\"$last\"" } else { "''" };
        let ear = if self.listens { "heard" } else { "''" };
        format!(
            "  {}{tail}) turn {number} {} {target} {ear} ;;",
            sh_quoted(&self.pattern),
            self.turns.len()
        )
    }
}

pub struct Fake {
    program: PathBuf,
    log: PathBuf,
    heard: PathBuf,
}

impl Fake {
    pub fn program(&self) -> Program {
        Program::at(&self.program)
    }

    pub fn calls(&self) -> Vec<String> {
        fs::read_to_string(&self.log)
            .unwrap_or_default()
            .lines()
            .map(str::to_owned)
            .collect()
    }

    pub fn heard(&self) -> String {
        fs::read_to_string(&self.heard).unwrap_or_default()
    }

    pub fn calls_once_there_are(&self, wanted: usize) -> Vec<String> {
        let deadline = Instant::now() + LOG_PATIENCE;
        while self.calls().len() < wanted && Instant::now() < deadline {
            thread::sleep(LOG_POLL);
        }
        self.calls()
    }
}

pub fn lines(calls: &[&str]) -> Vec<String> {
    calls.iter().map(|call| (*call).to_owned()).collect()
}

fn launcher() -> &'static Path {
    LAUNCHER_FILE.get_or_init(|| {
        let mut hasher = DefaultHasher::new();
        LAUNCHER.hash(&mut hasher);
        let shared = Path::new(SHARED_FOLDER);
        let file = shared.join(format!("fake-program-{:016x}.sh", hasher.finish()));
        if !file.exists() {
            fs::create_dir_all(shared).expect("the shared folder of the test binaries");
            let draft = shared.join(format!("fake-program-{}.draft", process::id()));
            fs::write(&draft, LAUNCHER).expect("the launcher of the fake programs");
            fs::set_permissions(&draft, fs::Permissions::from_mode(0o755))
                .expect("an executable launcher");
            fs::rename(&draft, &file).expect("the launcher in its place");
        }
        run_once_so_the_first_real_call_is_quick(&file);
        file
    })
}

fn run_once_so_the_first_real_call_is_quick(launcher: &Path) {
    let _ = Command::new(launcher)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status();
}

fn replies_folder(program: &Path) -> PathBuf {
    let parent = program.parent().expect("a folder for the fake program");
    fs::create_dir_all(parent).expect("the folder of the fake program");
    let name = program.file_name().expect("a program name");
    parent.join(format!("{}.replies", name.to_string_lossy()))
}

fn sh_quoted(text: &str) -> String {
    format!("'{}'", text.replace('\'', "'\\''"))
}
