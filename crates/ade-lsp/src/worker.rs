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

use crate::able::Able;
use crate::book::{Book, Page};
use crate::client::{Asked, Client, Heard};
use crate::error::LspError;
use crate::life::{Does, Happened, Keeper, Life};
use crate::pool::{Event, Key, Standing, Ways};
use crate::process::Process;
use crate::recipe::Tongue;
use crate::{root, uri};

const MOST_WAIT: usize = 64;
const MOST_OF_RUST: usize = 3;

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
    Leaves(PathBuf),
    Found(Key, Option<Program>),
    Begun(Key, u64, Result<Value, LspError>),
    Heard(Key, u64, Heard),
    Learned(Key, u64, String, Value),
    HasMistakes(Key, u64, PathBuf, i64, Result<Value, LspError>),
    Ends,
}

#[derive(Default)]
struct Server {
    keeper: Keeper,
    book: Book,
    able: Able,
    process: Option<Process>,
    program: Option<Program>,
    said: Vec<String>,
    turn: u64,
    questions: Vec<Question>,
    errands: Vec<String>,
    is_restless: bool,
    pushed: HashMap<PathBuf, Vec<Value>>,
    pulled: HashMap<PathBuf, Vec<Value>>,
    looks_at: BTreeMap<PathBuf, Duration>,
}

pub(crate) struct Worker {
    ways: Arc<Ways>,
    jobs: Sender<Job>,
    tells: Arc<dyn Fn(Event) + Send + Sync>,
    servers: BTreeMap<Key, Server>,
    homes: HashMap<PathBuf, Key>,
    began: Instant,
}

impl Server {
    fn standing(&self) -> Standing {
        match self.keeper.life() {
            Life::Ready if self.is_restless || !self.errands.is_empty() => Standing::Reading,
            Life::Ready => Standing::Ready,
            Life::Seeking | Life::Starting => Standing::Starting,
            Life::Asleep => Standing::Resting,
            Life::Missing => Standing::Missing {
                program: "",
                install: "",
            },
            Life::Fallen { again_at } => Standing::Fallen {
                starts_again: again_at.is_some(),
                said: self.said.clone(),
            },
        }
    }

    fn client(&self) -> Option<&Client> {
        let process = self.process.as_ref();
        process
            .filter(|_| self.keeper.life() == Life::Ready)
            .map(|process| &process.client)
    }

    fn tell(&self, method: &str, params: Option<&Value>) {
        if let (Some(client), Some(params)) = (self.client(), params) {
            client.tell(method, params);
        }
    }

    fn asks(&self, question: Question) {
        let Question {
            path,
            ability,
            method,
            params,
            gives,
        } = question;
        let given = match (self.client(), self.book.page(&path)) {
            (Some(_), Some(_)) if !self.able.can(ability) => Err(LspError::Unable),
            (Some(client), Some(page)) => {
                let asked = client.ask(method, &params(page));
                Ok((asked, Arc::clone(&page.text)))
            }
            (None, _) => Err(LspError::Gone),
            (_, None) => Err(LspError::Nobody),
        };
        gives.send(given).ok();
    }

    fn forgets_what_was_told(&mut self) {
        self.able = Able::default();
        self.errands.clear();
        self.is_restless = false;
        self.pushed.clear();
        self.pulled.clear();
        self.looks_at.clear();
    }

    fn forgets_the_process(&mut self) {
        self.forgets_what_was_told();
        for question in self.questions.drain(..) {
            question.gives.send(Err(LspError::Gone)).ok();
        }
    }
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
        let servers = self.servers.values();
        let due =
            servers.flat_map(|server| server.looks_at.values().copied().chain(server.keeper.due()));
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
            .map(|process| thread::spawn(move || process.ends()))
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
            Job::Leaves(root) => self.leaves(&root),
            Job::Found(key, program) => self.is_found(&key, program),
            Job::Begun(key, turn, answer) => self.has_begun(&key, turn, answer),
            Job::Heard(key, turn, heard) => self.hears(&key, turn, heard),
            Job::Learned(key, turn, method, params) => self.learns(&key, turn, &method, &params),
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

    fn leaves(&mut self, root: &Path) {
        let left: Vec<Key> = self
            .servers
            .keys()
            .filter(|key| key.root.starts_with(root))
            .cloned()
            .collect();
        for key in left {
            self.happens(&key, Happened::Unneeded);
            self.homes.retain(|_, home| *home != key);
            self.servers.remove(&key);
        }
    }

    fn time_passes(&mut self) {
        let keys: Vec<Key> = self.servers.keys().cloned().collect();
        for key in keys {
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
            Does::Seeks => self.seeks(key),
            Does::Starts => self.starts(key),
            Does::OpensTheFiles => self.opens_the_files(key),
            Does::Ends => {
                server.turn += 1;
                server.forgets_the_process();
                if let Some(process) = server.process.take() {
                    thread::spawn(move || process.ends());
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
                let recipe = key.tongue.recipe(&key.root);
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
            jobs.send(Job::Found(key, program)).ok();
        });
    }

    fn is_found(&mut self, key: &Key, program: Option<Program>) {
        let found = match program {
            Some(_) => Happened::Found,
            None => Happened::NotFound,
        };
        if let Some(server) = self.servers.get_mut(key) {
            server.program = program;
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
