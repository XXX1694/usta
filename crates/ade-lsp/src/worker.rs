mod patience;
mod server;
mod told;

use std::collections::{BTreeMap, HashMap};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender};
use std::thread;
use std::time::{Duration, Instant};

use ade_core::Program;
use serde_json::{Value, json};
use tokio::sync::oneshot;

use crate::book::Page;
use crate::client::{Asked, Heard};
use crate::error::LspError;
use crate::life::{Does, Happened, Life};
use crate::offer::Rewritten;
use crate::pool::{Event, Key, Standing, Ways};
use crate::recipe::{Recipe, Tongue};
use crate::{root, uri};
use server::Server;

const MOST_WAIT: usize = 64;
const MOST_OF_RUST: usize = 3;
const LOOKS_AGAIN_AFTER: Duration = Duration::from_secs(2);
const TIME_TO_END: Duration = Duration::from_secs(5);

pub(crate) type Written = Box<dyn FnOnce() -> Arc<str> + Send>;
pub(crate) type Given = Result<(Asked, Arc<str>), LspError>;

pub(crate) struct Question {
    pub(crate) path: PathBuf,
    pub(crate) ability: &'static str,
    pub(crate) method: &'static str,
    pub(crate) params: Box<dyn FnOnce(&Page) -> Value + Send>,
    pub(crate) gives: oneshot::Sender<Given>,
}

pub(crate) enum Job {
    Opens {
        path: PathBuf,
        within: PathBuf,
        text: Written,
    },
    Changes {
        path: PathBuf,
        text: Written,
    },
    IsSaved(PathBuf),
    Closes(PathBuf),
    ChangedOnTheDisk(Vec<PathBuf>),
    Asks(Question),
    AsksAgain(Key),
    SeeksAgain(Key),
    Leaves {
        root: PathBuf,
        within: Duration,
        gives: oneshot::Sender<()>,
    },
    LeavesTheGone,
    Found(Key, Recipe, Option<Program>),
    Begun(Key, u64, Result<Value, LspError>),
    Heard(Key, u64, Heard),
    Learned(Key, u64, String, Value),
    Rewrites(Key, Result<Vec<Rewritten>, LspError>),
    HasMistakes(Key, u64, PathBuf, i64, Result<Value, LspError>),
    Ends,
}

pub(crate) struct Worker {
    ways: Arc<Ways>,
    jobs: Sender<Job>,
    tells: Arc<dyn Fn(Event) + Send + Sync>,
    servers: BTreeMap<Key, Server>,
    homes: HashMap<PathBuf, Key>,
    began: Instant,
}

impl Worker {
    pub(crate) fn new(
        ways: Ways,
        jobs: Sender<Job>,
        tells: Arc<dyn Fn(Event) + Send + Sync>,
    ) -> Self {
        Self {
            ways: Arc::new(ways),
            jobs,
            tells,
            servers: BTreeMap::new(),
            homes: HashMap::new(),
            began: Instant::now(),
        }
    }

    fn now(&self) -> Duration {
        self.began.elapsed()
    }

    fn next_due(&self) -> Option<Duration> {
        let due = self.servers.values().flat_map(|server| {
            let answers = match server.is_silent {
                true => Some(self.now() + LOOKS_AGAIN_AFTER),
                false => self.is_silent_at(server),
            };
            let looks = server.looks_at.values().copied();
            looks.chain(server.keeper.due()).chain(answers)
        });
        due.min()
    }

    pub(crate) fn works(mut self, to_do: &Receiver<Job>) {
        loop {
            let next = match self.next_due() {
                Some(due) => to_do.recv_timeout(due.saturating_sub(self.now())),
                None => to_do.recv().map_err(|_| RecvTimeoutError::Disconnected),
            };
            match next {
                Ok(Job::Ends) | Err(RecvTimeoutError::Disconnected) => break,
                Ok(job) => self.does(job),
                Err(RecvTimeoutError::Timeout) => {}
            }
            self.time_passes();
        }
        let processes = self.servers.values_mut();
        let processes = processes.filter_map(|server| server.process.take());
        let ending: Vec<_> = processes
            .map(|process| thread::spawn(move || process.ends_within(TIME_TO_END)))
            .collect();
        for ending in ending {
            ending.join().ok();
        }
    }

    fn does(&mut self, job: Job) {
        match job {
            Job::Opens { path, within, text } => self.opens(&path, &within, text),
            Job::Changes { path, text } => self.changes(&path, text),
            Job::IsSaved(path) => self.is_saved(&path),
            Job::Closes(path) => self.closes(&path),
            Job::ChangedOnTheDisk(paths) => self.changed_on_the_disk(&paths),
            Job::Asks(question) => self.asks(question),
            Job::AsksAgain(key) => self.happens(&key, Happened::AskedAgain),
            Job::SeeksAgain(key) => self.seeks_again(&key),
            Job::Leaves {
                root,
                within,
                gives,
            } => self.leaves(|key| key.root.starts_with(&root), within, gives),
            Job::LeavesTheGone => {
                let (gives, _) = oneshot::channel();
                self.leaves(|key| !key.root.exists(), Duration::ZERO, gives);
            }
            Job::Found(key, recipe, program) => self.is_found(&key, recipe, program),
            Job::Begun(key, turn, answer) => self.has_begun(&key, turn, answer),
            Job::Heard(key, turn, heard) => self.hears(&key, turn, heard),
            Job::Learned(key, turn, method, params) => self.learns(&key, turn, &method, &params),
            Job::Rewrites(key, rewritten) => (self.tells)(Event::Rewrites(key, rewritten)),
            Job::HasMistakes(key, turn, path, version, answer) => {
                self.has_pulled(&key, turn, &path, version, answer);
            }
            Job::Ends => {}
        }
    }

    fn opens(&mut self, path: &Path, within: &Path, text: Written) {
        let Some(tongue) = Tongue::of_path(path) else {
            return;
        };
        let Some(root) = root::of(path, tongue, within) else {
            return;
        };
        let key = Key { root, tongue };
        self.homes.insert(path.to_owned(), key.clone());
        let server = self.servers.entry(key.clone()).or_default();
        let opened = server.book.opens(path, text());
        server.tell("textDocument/didOpen", opened.as_ref());
        self.happens(&key, Happened::Wanted);
        self.looks_soon(&key, path);
    }

    fn at_home(&mut self, path: &Path) -> Option<(Key, &mut Server)> {
        let key = self.homes.get(path)?.clone();
        let server = self.servers.get_mut(&key)?;
        Some((key, server))
    }

    fn changes(&mut self, path: &Path, text: Written) {
        let Some((key, server)) = self.at_home(path) else {
            return;
        };
        let only_whole = server.able.takes_only_whole_texts();
        let changed = server.book.changes(path, text(), only_whole);
        server.tell("textDocument/didChange", changed.as_ref());
        self.happens(&key, Happened::Wanted);
        self.looks_soon(&key, path);
    }

    fn is_saved(&mut self, path: &Path) {
        if let Some((_, server)) = self.at_home(path) {
            let saved = json!({ "textDocument": { "uri": uri::of(path) } });
            server.tell("textDocument/didSave", Some(&saved));
        }
    }

    fn closes(&mut self, path: &Path) {
        if let Some((_, server)) = self.at_home(path) {
            let closed = server.book.closes(path);
            server.tell("textDocument/didClose", closed.as_ref());
            server.looks_at.remove(path);
        }
        self.homes.remove(path);
    }

    fn changed_on_the_disk(&mut self, paths: &[PathBuf]) {
        const CREATED: u8 = 1;
        const CHANGED: u8 = 2;
        const DELETED: u8 = 3;
        for (key, server) in &self.servers {
            let inside = paths.iter().filter(|path| path.starts_with(&key.root));
            let changes = inside.map(|path| {
                let kind = match (path.exists(), server.book.page(path).is_some()) {
                    (false, _) => DELETED,
                    (true, true) => CHANGED,
                    (true, false) => CREATED,
                };
                json!({ "uri": uri::of(path), "type": kind })
            });
            let changes: Vec<Value> = changes.collect();
            if !changes.is_empty() {
                let told = json!({ "changes": changes });
                server.tell("workspace/didChangeWatchedFiles", Some(&told));
            }
        }
    }

    fn asks(&mut self, question: Question) {
        let Some((key, server)) = self.at_home(&question.path) else {
            question.gives.send(Err(LspError::Nobody)).ok();
            return;
        };
        let life = server.keeper.life();
        let will_answer = matches!(life, Life::Asleep | Life::Seeking | Life::Starting);
        if will_answer && server.questions.len() < MOST_WAIT {
            server.questions.push(question);
        } else {
            server.asks(question);
        }
        self.happens(&key, Happened::Wanted);
    }

    fn time_passes(&mut self) {
        let keys: Vec<Key> = self.servers.keys().cloned().collect();
        for key in keys {
            self.looks_whether_it_answers(&key);
            self.happens(&key, Happened::TimePassed);
            self.looks_at_what_is_due(&key);
        }
    }

    fn happens(&mut self, key: &Key, happened: Happened) {
        let now = self.now();
        let Some(server) = self.servers.get_mut(key) else {
            return;
        };
        let before = server.standing();
        if happened == Happened::Fell
            && let Some(process) = server.process.take()
        {
            server.said = process.last_words();
        }
        match server.keeper.takes(happened, now) {
            Does::Nothing => {}
            Does::Seeks => {
                server.sought_at = now;
                self.seeks(key);
            }
            Does::Starts => self.starts(key),
            Does::StartsAnew => {
                server.forgets_the_process();
                if let Some(process) = server.process.take() {
                    thread::spawn(move || drop(process));
                }
                self.starts(key);
            }
            Does::OpensTheFiles => self.opens_the_files(key),
            Does::Ends => {
                server.turn += 1;
                server.forgets_the_process();
                if let Some(process) = server.process.take() {
                    thread::spawn(move || process.ends_within(TIME_TO_END));
                }
            }
        }
        self.tells_how_it_stands(key, Some(&before));
    }

    fn tells_how_it_stands(&self, key: &Key, before: Option<&Standing>) {
        let Some(server) = self.servers.get(key) else {
            return;
        };
        let standing = server.standing();
        if before == Some(&standing) {
            return;
        }
        let standing = match standing {
            Standing::Missing { .. } => {
                let recipe = server.recipe;
                let recipe = recipe.unwrap_or_else(|| key.tongue.recipe(&key.root));
                Standing::Missing {
                    program: recipe.program,
                    install: recipe.install,
                }
            }
            standing => standing,
        };
        (self.tells)(Event::Standing(key.clone(), standing));
    }

    fn seeks(&self, key: &Key) {
        let (ways, jobs, key) = (Arc::clone(&self.ways), self.jobs.clone(), key.clone());
        thread::spawn(move || {
            let recipe = key.tongue.recipe(&key.root);
            let program = (ways.finds)(&key, &recipe);
            let fits = recipe.that_fits(program.as_ref());
            let program = match fits == recipe {
                true => program,
                false => (ways.finds)(&key, &fits),
            };
            jobs.send(Job::Found(key, fits, program)).ok();
        });
    }

    fn is_found(&mut self, key: &Key, recipe: Recipe, program: Option<Program>) {
        let found = match program {
            Some(_) => Happened::Found,
            None => Happened::NotFound,
        };
        if let Some(server) = self.servers.get_mut(key) {
            server.program = program;
            server.recipe = Some(recipe);
        }
        self.happens(key, found);
    }

    fn makes_room(&mut self, for_whom: &Key) {
        loop {
            let alive = self
                .servers
                .iter()
                .filter(|(key, server)| *key != for_whom && server.keeper.is_alive());
            let alive: Vec<(&Key, Duration)> = alive
                .map(|(key, server)| (key, server.keeper.used_at()))
                .collect();
            let is_rust = |(key, _): &&(&Key, Duration)| key.tongue == Tongue::Rust;
            let of_rust = alive.iter().filter(is_rust);
            let is_one_more = for_whom.tongue == Tongue::Rust;
            let is_full_of_rust = is_one_more && of_rust.clone().count() >= MOST_OF_RUST;
            let quietest = match (is_full_of_rust, alive.len() >= self.ways.at_most) {
                (true, _) => of_rust.min_by_key(|(_, used_at)| *used_at),
                (false, true) => alive.iter().min_by_key(|(_, used_at)| *used_at),
                (false, false) => None,
            };
            let Some(quietest) = quietest.map(|(key, _)| (*key).clone()) else {
                return;
            };
            self.happens(&quietest, Happened::Unneeded);
        }
    }
}
