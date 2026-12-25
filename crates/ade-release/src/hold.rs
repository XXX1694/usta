use std::fs::{File, TryLockError};
use std::path::Path;
use std::thread;
use std::time::{Duration, Instant};

const LOOKS_EVERY: Duration = Duration::from_millis(50);

#[derive(Debug, Default)]
pub struct Hold {
    _folders: Vec<File>,
}

impl Hold {
    pub fn on(folders: &[&Path]) -> Self {
        let held = |folder: &&Path| {
            let folder = File::open(folder).ok()?;
            folder.try_lock_shared().ok()?;
            Some(folder)
        };
        Self {
            _folders: folders.iter().filter_map(held).collect(),
        }
    }
}

pub(crate) fn is_held(folder: &Path) -> bool {
    let Ok(folder) = File::open(folder) else {
        return false;
    };
    matches!(folder.try_lock(), Err(TryLockError::WouldBlock))
}

pub(crate) fn alone_with(lock: &Path, patience: Duration) -> Option<File> {
    let until = Instant::now() + patience;
    let mut options = File::options();
    let file = options.create(true).truncate(false).write(true);
    let file = file.open(lock).ok()?;
    loop {
        match file.try_lock() {
            Ok(()) => return Some(file),
            Err(TryLockError::WouldBlock) if Instant::now() < until => thread::sleep(LOOKS_EVERY),
            Err(_) => return None,
        }
    }
}
