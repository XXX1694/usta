use std::cell::OnceCell;
use std::path::{Path, PathBuf};
use std::thread;

use thiserror::Error;
use tinyasr::{Models, lid};

use crate::lang::Lang;
use crate::pack::Pack;

const THREADS: usize = 4;

#[derive(Clone, Copy, Debug, Error, PartialEq, Eq)]
pub enum SayFail {
    #[error("the voice pack is not downloaded")]
    NoPack,
    #[error("the voice pack could not be loaded")]
    BadPack(Pack),
    #[error("recognition failed")]
    Failed,
}

pub struct Shelf {
    home: PathBuf,
    two: OnceCell<Models>,
    kazakh: OnceCell<Models>,
    ear: OnceCell<lid::Model>,
}

fn threads() -> usize {
    thread::available_parallelism().map_or(1, |all| all.get().min(THREADS))
}

fn models(home: &Path, pack: Pack) -> Result<Models, SayFail> {
    if !pack.is_ready(home) {
        return Err(SayFail::NoPack);
    }
    let read = Models::load_file(pack.asr(home), pack.vad(home));
    let mut models = read.map_err(|_| SayFail::BadPack(pack))?;
    models.set_threads(threads());
    Ok(models)
}

impl Shelf {
    pub fn new(home: impl Into<PathBuf>) -> Self {
        Self {
            home: home.into(),
            two: OnceCell::new(),
            kazakh: OnceCell::new(),
            ear: OnceCell::new(),
        }
    }

    pub fn home(&self) -> &Path {
        &self.home
    }

    pub fn has(&self, lang: Lang) -> bool {
        lang.pack().is_ready(&self.home)
    }

    pub fn models(&self, lang: Lang) -> Result<&Models, SayFail> {
        let pack = lang.pack();
        let place = match pack {
            Pack::KkKy => &self.kazakh,
            Pack::EnRuUk | Pack::Ear => &self.two,
        };
        if let Some(models) = place.get() {
            return Ok(models);
        }
        let read = models(&self.home, pack)?;
        Ok(place.get_or_init(|| read))
    }

    pub fn ear(&self, beside: Pack) -> Option<&lid::Model> {
        if let Some(ear) = self.ear.get() {
            return Some(ear);
        }
        if !Pack::Ear.is_ready(&self.home) {
            return None;
        }
        let vad = std::fs::read(beside.vad(&self.home)).ok()?;
        let Ok(mut ear) = lid::Model::from_file(Pack::ear(&self.home)) else {
            Pack::Ear.leaves(&self.home);
            return None;
        };
        ear.set_vad(&vad).ok()?;
        Some(self.ear.get_or_init(|| ear))
    }
}
