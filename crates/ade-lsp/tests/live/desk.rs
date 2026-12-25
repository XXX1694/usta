use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::mpsc::{Receiver, channel};
use std::thread;
use std::time::{Duration, Instant};

use ade_core::Program;
use ade_lsp::{Event, Key, PATIENCE, Servers, Standing, Tongue, Ways};
use tempfile::TempDir;

use crate::cases::Case;

const LONGEST: Duration = Duration::from_secs(180);
const PAUSE: Duration = Duration::from_millis(500);

pub struct Desk {
    _room: TempDir,
    pub servers: Servers,
    told: Receiver<Event>,
    pub main: PathBuf,
    pub other: PathBuf,
    pub key: Key,
    root: PathBuf,
    name: &'static str,
}

fn which(name: &str) -> Option<PathBuf> {
    let all = std::env::var_os("PATH")?;
    let mut all = std::env::split_paths(&all).map(|folder| folder.join(name));
    all.find(|path| path.is_file())
}

fn runs(line: &[&str], folder: &Path) {
    let Some((program, args)) = line.split_first() else {
        return;
    };
    let told = Command::new(program)
        .args(args)
        .current_dir(folder)
        .output();
    let told = told.unwrap();
    let complaint = String::from_utf8_lossy(&told.stderr).into_owned();
    assert!(told.status.success(), "{line:?}: {complaint}");
}

impl Desk {
    pub fn new(case: &Case) -> Self {
        let room = tempfile::tempdir().unwrap();
        let root = fs::canonicalize(room.path()).unwrap().join("shop");
        let files = case.files.iter().copied();
        let own = [(case.main_at, case.main), (case.other_at, case.other)];
        for (name, text) in files.chain(own) {
            let path = root.join(name);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, text).unwrap();
        }
        runs(case.before, &root);
        let (tells, told) = channel();
        let ways = Ways {
            finds: Box::new(|_, recipe| which(recipe.program).map(Program::at)),
            at_most: 6,
            patience: PATIENCE,
        };
        let servers = Servers::new(ways, move |event| {
            tells.send(event).ok();
        });
        let main = root.join(case.main_at);
        Self {
            key: Key {
                tongue: Tongue::of_path(&main).unwrap(),
                root: root.clone(),
            },
            other: root.join(case.other_at),
            name: case.name,
            _room: room,
            servers,
            told,
            main,
            root,
        }
    }

    pub fn until<T>(&self, what: &str, mut done: impl FnMut() -> Option<T>) -> T {
        let deadline = Instant::now() + LONGEST;
        loop {
            if let Some(found) = done() {
                return found;
            }
            assert!(Instant::now() < deadline, "{}: {what}", self.name);
            thread::sleep(PAUSE);
        }
    }

    pub fn opens(&self, text: &'static str) -> Duration {
        let begun = Instant::now();
        self.servers
            .opens(&self.main, &self.root, move || text.into());
        self.stands(|it| *it == Standing::Ready);
        begun.elapsed()
    }

    pub fn types(&self, text: &str) {
        let text = text.to_owned();
        self.servers.changes(&self.main, move || text.into());
    }

    fn hears<T>(&self, what: &str, mut takes: impl FnMut(Event) -> Option<T>) -> T {
        let deadline = Instant::now() + LONGEST;
        loop {
            let left = deadline.saturating_duration_since(Instant::now());
            let event = self.told.recv_timeout(left);
            let event = event.unwrap_or_else(|_| panic!("{}: {what}", self.name));
            if let Event::Standing(_, standing) = &event {
                println!("LIVE {} stands {standing:?}", self.name);
            }
            if let Some(found) = takes(event) {
                return found;
            }
        }
    }

    pub fn stands(&self, wanted: impl Fn(&Standing) -> bool) {
        self.hears("the standing", |event| match event {
            Event::Standing(_, standing) if wanted(&standing) => Some(()),
            _ => None,
        });
    }

    pub fn mistakes(&self, wanted: impl Fn(&[String]) -> bool) -> Vec<String> {
        self.hears("the mistakes", |event| {
            let Event::Mistakes { path, mistakes, .. } = event else {
                return None;
            };
            let words = mistakes.into_iter().map(|mistake| mistake.words);
            let words: Vec<String> = words.collect();
            (path == self.main && wanted(&words)).then_some(words)
        })
    }
}
