use std::collections::BTreeSet;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError};
use std::thread;
use std::time::{Duration, Instant};

use notify::{Config, EventKindMask, RecommendedWatcher, RecursiveMode, Watcher as _};

use crate::error::FileError;

const QUIET: Duration = Duration::from_millis(250);
const LONGEST_BURST: Duration = Duration::from_secs(2);
const MOST: usize = 5_000;
const NOT_SOURCES: [&str; 7] = [
    ".git",
    "target",
    "node_modules",
    "build",
    ".dart_tool",
    ".build",
    "Pods",
];

pub struct RootWatch {
    _system: RecommendedWatcher,
}

fn is_a_source(root: &Path, path: &Path) -> bool {
    let Ok(inside) = path.strip_prefix(root) else {
        return false;
    };
    let mut parts = inside.iter().filter_map(|part| part.to_str());
    !parts.any(|part| NOT_SOURCES.contains(&part))
}

impl RootWatch {
    pub fn begin(
        root: &Path,
        is_wanted: impl Fn(&Path) -> bool + Send + 'static,
        on_change: impl Fn(Vec<PathBuf>) + Send + 'static,
    ) -> Result<Self, FileError> {
        let asked = root.to_owned();
        let root = std::fs::canonicalize(root)?;
        let (stirs, inbox) = mpsc::channel::<Vec<PathBuf>>();
        let mut system = RecommendedWatcher::new(
            move |event: notify::Result<notify::Event>| {
                if let Ok(event) = event {
                    stirs.send(event.paths).ok();
                }
            },
            Config::default().with_event_kinds(EventKindMask::CORE),
        )
        .map_err(|error| FileError::Read(io::Error::other(error)))?;
        system
            .watch(&root, RecursiveMode::Recursive)
            .map_err(|error| FileError::Read(io::Error::other(error)))?;
        thread::Builder::new()
            .name("usta-root-watch".to_owned())
            .spawn(move || {
                let is_wanted = |path: &Path| is_a_source(&root, path) && is_wanted(path);
                gathers(&inbox, is_wanted, |paths| {
                    let as_asked = paths.iter().map(|path| {
                        let inside = path.strip_prefix(&root).unwrap_or(path);
                        asked.join(inside)
                    });
                    on_change(as_asked.collect());
                });
            })?;
        Ok(Self { _system: system })
    }
}

fn gathers(
    inbox: &Receiver<Vec<PathBuf>>,
    is_wanted: impl Fn(&Path) -> bool,
    on_change: impl Fn(Vec<PathBuf>),
) {
    while let Ok(first) = inbox.recv() {
        let began = Instant::now();
        let mut stirred = BTreeSet::new();
        let mut next = Some(first);
        while let Some(paths) = next.take() {
            let wanted = paths.into_iter().filter(|path| is_wanted(path));
            stirred.extend(wanted.take(MOST));
            let left = LONGEST_BURST.saturating_sub(began.elapsed()).min(QUIET);
            next = match inbox.recv_timeout(left) {
                Ok(paths) => Some(paths),
                Err(RecvTimeoutError::Timeout | RecvTimeoutError::Disconnected) => None,
            };
        }
        if !stirred.is_empty() {
            on_change(stirred.into_iter().take(MOST).collect());
        }
    }
}

#[cfg(test)]
mod tests {
    use std::fs;

    use super::*;

    #[test]
    fn a_source_that_changes_anywhere_under_the_root_is_told() {
        let room = tempfile::tempdir().unwrap();
        let root = fs::canonicalize(room.path()).unwrap();
        for folder in ["src/deep", "target/debug"] {
            fs::create_dir_all(root.join(folder)).unwrap();
        }
        let (tells, told) = mpsc::channel();
        let is_rust = |path: &Path| path.extension().is_some_and(|it| it == "rs");
        let _watch = RootWatch::begin(&root, is_rust, move |paths| {
            tells.send(paths).ok();
        })
        .unwrap();
        thread::sleep(Duration::from_millis(100));
        for file in ["target/debug/made.rs", "src/notes.txt", "src/deep/cart.rs"] {
            fs::write(root.join(file), "one").unwrap();
        }
        let paths = told.recv_timeout(Duration::from_secs(20)).unwrap();
        assert_eq!(paths, [root.join("src/deep/cart.rs")]);
    }
}
