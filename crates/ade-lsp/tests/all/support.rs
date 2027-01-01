use std::env;
use std::fs;
use std::path::PathBuf;
use std::sync::mpsc::{Receiver, channel};
use std::thread;
use std::time::{Duration, Instant};

use ade_core::Program;
use ade_lsp::{Event, Key, Servers, Standing, Tongue, Ways};
use tempfile::TempDir;

use crate::pretend::{LOG, MODE};

const HANGS: Duration = Duration::from_secs(60);
pub const PATIENCE: Duration = Duration::from_secs(3);

pub struct Desk {
    pub room: TempDir,
    pub servers: Servers,
    pub told: Receiver<Event>,
    pub path: PathBuf,
}

pub fn until<T>(what: &str, mut done: impl FnMut() -> Option<T>) -> T {
    let deadline = Instant::now() + HANGS;
    loop {
        if let Some(found) = done() {
            return found;
        }
        assert!(Instant::now() < deadline, "timed out waiting for {what}");
        thread::sleep(Duration::from_millis(10));
    }
}

pub fn lives(process: u32) -> bool {
    let asked = std::process::Command::new("/bin/ps")
        .args(["-o", "stat=", "-p", &process.to_string()])
        .output()
        .unwrap();
    let state = String::from_utf8_lossy(&asked.stdout).trim().to_owned();
    !state.is_empty() && !state.starts_with('Z')
}

impl Desk {
    pub fn new(mode: &'static str) -> Self {
        let room = tempfile::tempdir().unwrap();
        let root = room.path().join("my \u{446}\u{435}\u{43d}\u{430}");
        fs::create_dir(&root).unwrap();
        fs::write(root.join("Cargo.toml"), "").unwrap();
        let log = room.path().join("log");
        let program = move || {
            let me = env::current_exe().unwrap();
            Program::at("/usr/bin/env").with(&[
                &format!("{MODE}={mode}"),
                &format!("{LOG}={}", log.display()),
                &me.to_string_lossy(),
                "--exact",
                "pretend::serves",
                "--nocapture",
                "--test-threads=1",
            ])
        };
        let (tells, told) = channel();
        let ways = Ways {
            finds: Box::new(move |_, _| (mode != "missing").then(&program)),
            at_most: 6,
            patience: PATIENCE,
        };
        let servers = Servers::new(ways, move |event| {
            tells.send(event).ok();
        });
        Self {
            path: root.join("total.rs"),
            servers,
            told,
            room,
        }
    }

    pub fn opens(&self, text: &str) {
        let text = text.to_owned();
        let within = self.path.parent().unwrap();
        self.servers.opens(&self.path, within, move || text.into());
    }

    pub fn key(&self) -> Key {
        let root = self.path.parent().unwrap().to_owned();
        let tongue = Tongue::Rust;
        Key { root, tongue }
    }

    pub fn changes(&self, text: &str) {
        let text = text.to_owned();
        self.servers.changes(&self.path, move || text.into());
    }

    pub fn log(&self) -> Vec<String> {
        let log = fs::read_to_string(self.room.path().join("log")).unwrap_or_default();
        log.lines().map(str::to_owned).collect()
    }

    pub fn numbers(&self, name: &str) -> Vec<u32> {
        let log = self.log();
        let numbers = log.iter().filter_map(|line| line.strip_prefix(name));
        numbers
            .map(|number| number.trim().parse().unwrap())
            .collect()
    }

    pub fn stands(&self, wanted: impl Fn(&Standing) -> bool) -> Standing {
        until("the server to stand so", || {
            match self.told.recv_timeout(HANGS).unwrap() {
                Event::Standing(_, standing) if wanted(&standing) => Some(standing),
                _ => None,
            }
        })
    }

    pub fn mistakes(&self, wanted: usize) -> Vec<String> {
        until("the mistakes", || {
            Some(self.next_mistakes()).filter(|words| words.len() == wanted)
        })
    }

    pub fn next_mistakes(&self) -> Vec<String> {
        until("a word about mistakes", || {
            words_of(self.told.recv_timeout(HANGS).unwrap())
        })
    }

    pub fn has_heard_all_the_server_said(&self) {
        for _ in 0..2 {
            self.servers.tells_of(&self.path, 0).wait().unwrap();
        }
    }

    pub fn mistakes_told_by_now(&self) -> Vec<Vec<String>> {
        self.told.try_iter().filter_map(words_of).collect()
    }
}

fn words_of(event: Event) -> Option<Vec<String>> {
    let Event::Mistakes { of, mistakes, .. } = event else {
        return None;
    };
    let words = mistakes.iter().map(|one| of[one.place.clone()].to_owned());
    Some(words.collect())
}
