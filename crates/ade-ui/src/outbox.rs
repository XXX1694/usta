use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use ade_core::{Layout, Prefs, PrefsError, SavedPrompts};

pub trait Kept: Send + 'static {
    fn keep(&self, file: &Path) -> Result<(), PrefsError>;
}

impl Kept for Prefs {
    fn keep(&self, file: &Path) -> Result<(), PrefsError> {
        self.save(file)
    }
}

impl Kept for SavedPrompts {
    fn keep(&self, file: &Path) -> Result<(), PrefsError> {
        self.save(file)
    }
}

impl Kept for Layout {
    fn keep(&self, file: &Path) -> Result<(), PrefsError> {
        self.save(file)
    }
}

#[derive(Debug)]
pub struct Outbox<T> {
    waiting: Arc<Mutex<Option<(PathBuf, T)>>>,
    writing: Arc<Mutex<()>>,
}

impl<T> Clone for Outbox<T> {
    fn clone(&self) -> Self {
        Self {
            waiting: self.waiting.clone(),
            writing: self.writing.clone(),
        }
    }
}

impl<T> Default for Outbox<T> {
    fn default() -> Self {
        Self {
            waiting: Arc::default(),
            writing: Arc::default(),
        }
    }
}

impl<T: Kept> Outbox<T> {
    pub fn put(&self, file: PathBuf, value: T) {
        *held(&self.waiting) = Some((file, value));
    }

    pub fn write(&self) -> Option<Result<(), PrefsError>> {
        let _writing = held(&self.writing);
        let (file, value) = held(&self.waiting).take()?;
        Some(value.keep(&file))
    }
}

fn held<T>(lock: &Mutex<T>) -> MutexGuard<'_, T> {
    lock.lock().unwrap_or_else(PoisonError::into_inner)
}

#[cfg(test)]
mod tests {
    use std::sync::mpsc;
    use std::thread;
    use std::time::Duration;

    use ade_core::Prefs;
    use tempfile::TempDir;

    use super::{Outbox, held};

    fn chosen(size: f32) -> Prefs {
        Prefs {
            terminal_font_size: size,
            ..Prefs::default()
        }
    }

    #[test]
    fn the_newest_choice_is_written_once() {
        let home = TempDir::new().unwrap();
        let file = home.path().join("settings.json");
        let outbox = Outbox::default();
        assert!(outbox.write().is_none());

        outbox.put(file.clone(), chosen(12.));
        outbox.put(file.clone(), chosen(16.));

        assert!(matches!(outbox.write(), Some(Ok(()))));
        assert_eq!(Prefs::load(&file).unwrap().terminal_font_size, 16.);
        assert!(outbox.write().is_none());
    }

    #[test]
    fn a_write_waits_for_the_one_that_is_running() {
        let home = TempDir::new().unwrap();
        let file = home.path().join("settings.json");
        let outbox = Outbox::default();
        outbox.put(file.clone(), chosen(16.));
        let running = held(&outbox.writing);
        let (done, finished) = mpsc::channel();
        let at_quit = outbox.clone();
        let quitting = thread::spawn(move || {
            let written = at_quit.write();
            done.send(()).unwrap();
            written
        });

        assert!(finished.recv_timeout(Duration::from_millis(100)).is_err());
        assert!(!file.exists());
        drop(running);

        assert!(matches!(quitting.join().unwrap(), Some(Ok(()))));
        assert_eq!(Prefs::load(&file).unwrap().terminal_font_size, 16.);
    }
}
