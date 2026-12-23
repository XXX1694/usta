use std::path::Path;
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use notify::{Config, EventKindMask, RecommendedWatcher, RecursiveMode, Watcher};

use crate::error::GitError;
use crate::relevance::{Filter, Relevance};
use crate::repo;

const QUIET: Duration = Duration::from_millis(250);
const LONGEST_BURST: Duration = Duration::from_secs(2);

enum Signal {
    Event(notify::Result<notify::Event>),
    Stop,
}

struct Burst {
    started: Instant,
    latest: Instant,
    relearn: bool,
}

pub struct Watch {
    watcher: Option<RecommendedWatcher>,
    signals: Sender<Signal>,
    thread: Option<JoinHandle<()>>,
}

pub fn watch(root: &Path, on_change: impl Fn() + Send + 'static) -> Result<Watch, GitError> {
    let repo = repo::open(root)?;
    let root = repo::root(&repo)?;
    let git_dir = repo::git_dir(&repo)?;
    let filter = Filter::new(root.clone(), git_dir.clone());
    let mut folders = vec![root.as_path()];
    if !git_dir.starts_with(&root) {
        folders.push(&git_dir);
    }
    begin(&folders, RecursiveMode::Recursive, filter, on_change)
}

pub(crate) trait Judge: Send + 'static {
    fn judge(&self, event: &notify::Result<notify::Event>) -> Relevance;

    fn relearn(&mut self) {}
}

pub(crate) fn begin(
    folders: &[&Path],
    depth: RecursiveMode,
    judge: impl Judge,
    on_change: impl Fn() + Send + 'static,
) -> Result<Watch, GitError> {
    let (signals, inbox) = mpsc::channel();
    let events = signals.clone();
    let mut watcher = RecommendedWatcher::new(
        move |event| {
            let _ = events.send(Signal::Event(event));
        },
        Config::default().with_event_kinds(EventKindMask::CORE),
    )?;
    for folder in folders {
        watcher.watch(folder, depth)?;
    }
    let thread = thread::Builder::new()
        .name("usta-git-watch".to_owned())
        .spawn(move || debounce(&inbox, judge, on_change))?;
    Ok(Watch {
        watcher: Some(watcher),
        signals,
        thread: Some(thread),
    })
}

impl Drop for Watch {
    fn drop(&mut self) {
        drop(self.watcher.take());
        let _ = self.signals.send(Signal::Stop);
        if let Some(thread) = self.thread.take()
            && thread.thread().id() != thread::current().id()
        {
            let _ = thread.join();
        }
    }
}

impl Burst {
    fn deadline(&self) -> Instant {
        (self.latest + QUIET).min(self.started + LONGEST_BURST)
    }
}

fn debounce(inbox: &Receiver<Signal>, mut filter: impl Judge, on_change: impl Fn()) {
    let mut burst: Option<Burst> = None;
    loop {
        let wait = burst
            .as_ref()
            .map(|burst| burst.deadline().saturating_duration_since(Instant::now()));
        if wait == Some(Duration::ZERO) {
            let relearn = burst.take().is_some_and(|burst| burst.relearn);
            on_change();
            if relearn {
                filter.relearn();
            }
            continue;
        }
        let signal = match wait {
            Some(wait) => inbox.recv_timeout(wait),
            None => inbox.recv().map_err(|_| RecvTimeoutError::Disconnected),
        };
        match signal {
            Ok(Signal::Event(event)) => {
                let relevance = filter.judge(&event);
                if relevance == Relevance::Noise {
                    continue;
                }
                let now = Instant::now();
                let burst = burst.get_or_insert(Burst {
                    started: now,
                    latest: now,
                    relearn: false,
                });
                burst.latest = now;
                burst.relearn |= relevance == Relevance::Layout;
            }
            Err(RecvTimeoutError::Timeout) => {}
            Ok(Signal::Stop) | Err(RecvTimeoutError::Disconnected) => return,
        }
    }
}
