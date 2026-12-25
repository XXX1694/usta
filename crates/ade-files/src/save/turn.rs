use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, LazyLock, Mutex, MutexGuard, PoisonError};

type Turns = HashMap<PathBuf, Arc<Mutex<()>>>;

static TURNS: LazyLock<Mutex<Turns>> = LazyLock::new(Mutex::default);

pub(super) struct Turn {
    path: PathBuf,
    lock: Arc<Mutex<()>>,
}

pub(super) fn of(path: &Path) -> Turn {
    let mut turns = held(&TURNS);
    Turn {
        path: path.to_owned(),
        lock: turns.entry(path.to_owned()).or_default().clone(),
    }
}

impl Turn {
    pub(super) fn wait(&self) -> MutexGuard<'_, ()> {
        held(&self.lock)
    }
}

impl Drop for Turn {
    fn drop(&mut self) {
        const HERE_AND_IN_THE_LIST: usize = 2;
        let mut turns = held(&TURNS);
        if Arc::strong_count(&self.lock) == HERE_AND_IN_THE_LIST {
            turns.remove(&self.path);
        }
    }
}

fn held<T>(lock: &Mutex<T>) -> MutexGuard<'_, T> {
    lock.lock().unwrap_or_else(PoisonError::into_inner)
}
