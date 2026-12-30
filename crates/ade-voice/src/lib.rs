mod fetch;
mod hear;
mod pack;
mod say;

pub use fetch::{FetchFail, Going, Web};
pub use hear::{HearFail, Hearing};
pub use pack::{Kind, Pack, PackFail, TINYASR_GIT, WEIGHTS_REV};
pub use say::{SayFail, words_of};

use std::fs;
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
        Self {
            folder: home.as_ref().join(FOLDER),
            web: Web::huggingface(),
        }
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

    pub fn ensure(&self, pack: Pack, going: &Going) -> Result<(), FetchFail> {
        if self.has(pack) {
            going.done();
            return Ok(());
        }
        disk::create_own_folder(&self.folder).map_err(|error| FetchFail::NoRights {
            folder: self.folder.clone(),
            detail: error.to_string(),
        })?;
        fetch::bring(&self.web, pack, &self.folder, going)
    }

    pub fn recognize(&self, pack: Pack, lang: &str, pcm: &[f32]) -> Result<String, SayFail> {
        if !self.has(pack) {
            return Err(SayFail::NoPack);
        }
        say::recognize(&self.folder, pack, lang, pcm)
    }

    pub fn hear(&self) -> Result<Hearing, HearFail> {
        Hearing::open()
    }

    pub fn forget(&self, pack: Pack) {
        let folder = pack.folder(&self.folder);
        let _ = fs::remove_file(pack.mark(&self.folder));
        let _ = fs::remove_file(pack.asr(&self.folder));
        let _ = fs::remove_file(pack.vad(&self.folder));
        let _ = fs::remove_dir_all(&folder);
    }
}

pub fn pack_for(code: &str) -> Pack {
    Pack::for_code(code)
}

pub fn lang_for(code: &str) -> &'static str {
    Pack::lang_for(code)
}

