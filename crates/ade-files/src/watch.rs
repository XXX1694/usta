use std::collections::HashMap;
use std::fs;
use std::io;
use std::os::unix::fs::MetadataExt as _;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use notify::{Config, EventKindMask, RecommendedWatcher, RecursiveMode, Watcher as _};

use crate::error::FileError;
use crate::stamp::{Seen, Stamp};

const QUIET: Duration = Duration::from_millis(40);
const LONGEST_BURST: Duration = Duration::from_millis(250);
const LOOKS_AGAIN: Duration = Duration::from_secs(1);
const DEEPEST: usize = 64;

enum Word {
    Stirred,
    Follow(PathBuf, Option<Seen>),
    Leave(PathBuf),
    Look,
    Stop,
}

pub struct Watch {
    words: Sender<Word>,
    thread: Option<JoinHandle<()>>,
}

type Folder = (u64, u64);

struct Watcher<F> {
    system: RecommendedWatcher,
    folders: HashMap<PathBuf, Folder>,
    followed: HashMap<PathBuf, Option<Seen>>,
    on_change: F,
}

impl Watch {
    pub fn begin(on_change: impl Fn(Vec<PathBuf>) + Send + 'static) -> Result<Self, FileError> {
        let (words, inbox) = mpsc::channel();
        let stirs = words.clone();
        let system = RecommendedWatcher::new(
            move |_event| {
                stirs.send(Word::Stirred).ok();
            },
            Config::default().with_event_kinds(EventKindMask::CORE),
        )
        .map_err(|error| FileError::Read(io::Error::other(error)))?;
        let watcher = Watcher {
            system,
            folders: HashMap::new(),
            followed: HashMap::new(),
            on_change,
        };
        let thread = thread::Builder::new()
            .name("usta-file-watch".to_owned())
            .spawn(move || watcher.listen(&inbox))?;
        Ok(Self {
            words,
            thread: Some(thread),
        })
    }

    pub fn follow(&self, path: &Path, known: Option<&Stamp>) {
        let seen = known.and_then(Stamp::seen);
        self.say(Word::Follow(path.to_owned(), seen));
    }

    pub fn leave(&self, path: &Path) {
        self.say(Word::Leave(path.to_owned()));
    }

    pub fn look_now(&self) {
        self.say(Word::Look);
    }

    fn say(&self, word: Word) {
        self.words.send(word).ok();
    }
}

impl Drop for Watch {
    fn drop(&mut self) {
        self.say(Word::Stop);
        if let Some(thread) = self.thread.take()
            && thread.thread().id() != thread::current().id()
        {
            thread.join().ok();
        }
    }
}

impl<F: Fn(Vec<PathBuf>)> Watcher<F> {
    fn listen(mut self, inbox: &Receiver<Word>) {
        let mut burst: Option<(Instant, Instant)> = None;
        let mut again: Option<Instant> = None;
        loop {
            let rests = burst.map(|(began, latest)| (latest + QUIET).min(began + LONGEST_BURST));
            let word = match rests.into_iter().chain(again).min() {
                None => inbox.recv().map_err(|_| RecvTimeoutError::Disconnected),
                Some(until) => match until.saturating_duration_since(Instant::now()) {
                    Duration::ZERO => Err(RecvTimeoutError::Timeout),
                    left => inbox.recv_timeout(left),
                },
            };
            match word {
                Ok(Word::Stirred) => {
                    let now = Instant::now();
                    burst = Some((burst.map_or(now, |(began, _)| began), now));
                }
                Ok(Word::Follow(path, seen)) => {
                    self.followed.insert(path, seen);
                    again = self.watches_and_looks().or(again);
                }
                Ok(Word::Leave(path)) => {
                    self.followed.remove(&path);
                    self.watch_the_folders();
                }
                Ok(Word::Look) => again = self.watches_and_looks().or(again),
                Err(RecvTimeoutError::Timeout) => {
                    burst = None;
                    again = again.filter(|again| *again > Instant::now());
                    again = self.watches_and_looks().or(again);
                }
                Ok(Word::Stop) | Err(RecvTimeoutError::Disconnected) => return,
            }
        }
    }

    fn watches_and_looks(&mut self) -> Option<Instant> {
        let before = self.folders.clone();
        self.watch_the_folders();
        self.look();
        (self.folders != before).then(|| Instant::now() + LOOKS_AGAIN)
    }

    fn look(&mut self) {
        let mut changed = Vec::new();
        for (path, known) in &mut self.followed {
            let now = fs::metadata(path).ok().map(|known| Seen::of(&known));
            if now != *known {
                *known = now;
                changed.push(path.clone());
            }
        }
        if !changed.is_empty() {
            (self.on_change)(changed);
        }
    }

    fn watch_the_folders(&mut self) {
        for _ in 0..DEEPEST {
            if !self.watches_other_folders() {
                return;
            }
        }
    }

    fn watches_other_folders(&mut self) -> bool {
        let before = self.folders.clone();
        let wanted: HashMap<PathBuf, Folder> = self
            .followed
            .keys()
            .flat_map(|path| around(path))
            .filter_map(|folder| {
                let known = fs::metadata(&folder).ok()?;
                Some((folder, (known.dev(), known.ino())))
            })
            .collect();
        let system = &mut self.system;
        self.folders.retain(|folder, known| {
            let stays = wanted.get(folder) == Some(known);
            if !stays {
                system.unwatch(folder).ok();
            }
            stays
        });
        let mut went_meanwhile = false;
        for (folder, known) in wanted {
            if self.folders.contains_key(&folder) {
                continue;
            }
            match system.watch(&folder, RecursiveMode::NonRecursive) {
                Ok(()) => drop(self.folders.insert(folder, known)),
                Err(_) => went_meanwhile |= !folder.exists(),
            }
        }
        went_meanwhile || self.folders != before
    }
}

fn around(path: &Path) -> impl Iterator<Item = PathBuf> {
    let target = fs::canonicalize(path).ok();
    let itself = target.clone().filter(|target| target.is_dir());
    [Some(path.to_owned()), target]
        .into_iter()
        .flatten()
        .filter_map(|path| nearest_folder(&path))
        .chain(itself)
}

fn nearest_folder(path: &Path) -> Option<PathBuf> {
    path.ancestors()
        .skip(1)
        .find_map(|folder| fs::canonicalize(folder).ok())
}
