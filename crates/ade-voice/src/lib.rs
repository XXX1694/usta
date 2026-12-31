mod ask;
mod fetch;
mod follow;
mod hear;
mod lang;
mod listen;
mod pack;
#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
mod rate;
mod shelf;

pub use fetch::{FetchFail, Going, Web};
pub use follow::words_of;
pub use hear::{HearFail, Hearing, Mouth, Sound};
pub use lang::Lang;
pub use listen::{Fail, Listening, Told};
pub use pack::{Pack, TINYASR_GIT, WEIGHTS_REV};
pub use shelf::SayFail;

use std::path::{Path, PathBuf};

use ade_core::disk;

const FOLDER: &str = "voice";

#[derive(Clone, Debug)]
pub struct Door {
    folder: PathBuf,
    web: Web,
}

impl Door {
    pub fn new(home: impl AsRef<Path>) -> Self {
        Self::with_web(home, Web::huggingface())
    }

    pub fn with_web(home: impl AsRef<Path>, web: Web) -> Self {
        Self {
            folder: home.as_ref().join(FOLDER),
            web,
        }
    }

    pub fn folder(&self) -> &Path {
        &self.folder
    }

    pub fn has(&self, pack: Pack) -> bool {
        pack.is_ready(&self.folder)
    }

    pub fn is_ready_for(&self, lang: Lang) -> bool {
        self.has(lang.pack()) && self.has(Pack::Ear)
    }

    pub fn readies(&self, lang: Lang, going: &Going) -> Result<(), FetchFail> {
        disk::create_own_folder(&self.folder).map_err(|error| FetchFail::NoRights {
            folder: self.folder.clone(),
            detail: error.to_string(),
        })?;
        let could_do_without = self.has(lang.pack());
        let wanted = [lang.pack(), Pack::Ear];
        let missing: Vec<Pack> = wanted.into_iter().filter(|it| !self.has(*it)).collect();
        match fetch::bring(&self.web, &missing, &self.folder, going) {
            Err(fail) if could_do_without && fail != FetchFail::Cancelled => {
                going.done();
                Ok(())
            }
            brought => brought,
        }
    }

    pub fn listens(&self, first: Lang) -> Result<Listening, HearFail> {
        ask::may_listen()?;
        Ok(self.follows(Hearing::open()?, first))
    }

    pub fn follows(&self, hearing: Hearing, first: Lang) -> Listening {
        Listening::begins(hearing, &self.folder, self.web.clone(), first)
    }

    pub fn forgets(&self, pack: Pack) {
        pack.leaves(&self.folder);
    }
}
