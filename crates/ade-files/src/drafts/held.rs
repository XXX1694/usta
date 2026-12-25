use std::collections::HashMap;
use std::fs::File;
use std::os::unix::fs::OpenOptionsExt as _;
use std::path::Path;
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::thread;
use std::time::{Duration, Instant};

use super::Turn;

const LOCK_FILE: &str = "lock";
const ONLY_MINE: u32 = 0o600;
const LONGEST_WAIT: Duration = Duration::from_secs(2);
const PAUSE: Duration = Duration::from_millis(2);

pub(super) struct Held<'a> {
    pub(super) latest: MutexGuard<'a, HashMap<String, Turn>>,
    between_processes: Option<File>,
}

impl Held<'_> {
    pub(super) fn may_clear(&self) -> bool {
        self.between_processes.is_some()
    }
}

pub(super) fn hold<'a>(latest: &'a Mutex<HashMap<String, Turn>>, folder: &Path) -> Held<'a> {
    let latest = latest.lock().unwrap_or_else(PoisonError::into_inner);
    Held {
        latest,
        between_processes: locked(folder),
    }
}

fn locked(folder: &Path) -> Option<File> {
    let file = File::options()
        .create(true)
        .truncate(false)
        .write(true)
        .mode(ONLY_MINE)
        .open(folder.join(LOCK_FILE))
        .ok()?;
    let began = Instant::now();
    while file.try_lock().is_err() {
        if began.elapsed() > LONGEST_WAIT {
            return None;
        }
        thread::sleep(PAUSE);
    }
    Some(file)
}
