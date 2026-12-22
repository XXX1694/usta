use std::collections::BTreeMap;
use std::fs;
use std::io;
use std::path::PathBuf;
use std::sync::{Arc, Mutex, MutexGuard, Once, PoisonError};

type Noted = BTreeMap<String, String>;

#[derive(Clone, Debug, Default)]
pub struct Boots {
    file: Option<PathBuf>,
    turn: Arc<Mutex<()>>,
    looked_back: Arc<Once>,
}

impl Boots {
    pub fn noted_in(file: impl Into<PathBuf>) -> Self {
        Self {
            file: Some(file.into()),
            ..Self::default()
        }
    }

    pub(super) fn are_noted(&self) -> bool {
        self.file.is_some()
    }

    pub(super) fn began(&self, udid: &str, booted_at: String) {
        self.change(|noted| noted.insert(udid.to_owned(), booted_at.clone()) != Some(booted_at));
    }

    pub(super) fn ended(&self, udid: &str) {
        self.change(|noted| noted.remove(udid).is_some());
    }

    pub(super) fn look_back_once(&self, end: impl FnOnce(Noted)) {
        self.looked_back.call_once(|| {
            let noted = self.noted();
            if !noted.is_empty() {
                end(noted);
            }
        });
    }

    fn change(&self, change: impl FnOnce(&mut Noted) -> bool) {
        let _turn = self.turn();
        let mut noted = self.noted();
        if change(&mut noted)
            && let Err(error) = self.write(&noted)
        {
            tracing::warn!(%error, "the simulators that Usta booted could not be noted");
        }
    }

    fn noted(&self) -> Noted {
        let text = self.file.as_ref().map(fs::read_to_string);
        let Some(Ok(text)) = text else {
            return Noted::default();
        };
        serde_json::from_str(&text).unwrap_or_else(|error| {
            tracing::warn!(%error, "the notes about booted simulators are unreadable");
            Noted::default()
        })
    }

    fn write(&self, noted: &Noted) -> io::Result<()> {
        let Some(file) = &self.file else {
            return Ok(());
        };
        if let Some(folder) = file.parent() {
            fs::create_dir_all(folder)?;
        }
        let fresh = file.with_extension("new");
        fs::write(&fresh, serde_json::to_vec_pretty(noted)?)?;
        fs::rename(&fresh, file)
    }

    fn turn(&self) -> MutexGuard<'_, ()> {
        self.turn.lock().unwrap_or_else(PoisonError::into_inner)
    }
}
