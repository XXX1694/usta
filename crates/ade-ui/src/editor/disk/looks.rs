use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, OnceLock, PoisonError};

use ade_files::{Basis, Found, Meeting, Met, Opened, Spans, Stamp, Watch, open_after};
use tokio::sync::mpsc::{UnboundedReceiver, UnboundedSender, unbounded_channel};

use super::{Disk, Read, Shut};
use crate::editor::parting::{Parting, Road};

pub type Stirred = UnboundedReceiver<Vec<PathBuf>>;

pub(super) struct Eye {
    watch: OnceLock<Option<Watch>>,
    tells: UnboundedSender<Vec<PathBuf>>,
    told: Mutex<Option<Stirred>>,
}

pub struct Came {
    pub now: Opened,
    pub met: Met,
    pub after: Arc<str>,
    pub parting: Option<Arc<Parting>>,
    pub stands_on: Option<Basis>,
    pub is_on_the_way: bool,
}

impl Came {
    fn new(ours: &str, now: Opened, mut met: Met) -> Self {
        let after: Arc<str> = match &met.meeting {
            Meeting::Theirs(edits) | Meeting::Both(edits) => edits.apply(ours).map(Into::into),
            Meeting::Same | Meeting::Clash(_) => None,
        }
        .unwrap_or_else(|| ours.into());
        if let Some(over) = met.overwritten.as_mut().filter(|_| *now.text != *after) {
            let edits = Spans::between(&now.text, &after);
            for place in &mut over.places {
                place.now = edits.carry(place.now.start)..edits.carry(place.now.end);
            }
        }
        Self {
            now,
            met,
            after,
            parting: None,
            stands_on: None,
            is_on_the_way: false,
        }
    }
}

pub enum Looked {
    AsItWas,
    Gone,
    Came(Box<Came>),
    Became(Shut),
}

impl Default for Eye {
    fn default() -> Self {
        let (tells, told) = unbounded_channel();
        Self {
            watch: OnceLock::new(),
            tells,
            told: Mutex::new(Some(told)),
        }
    }
}

impl Eye {
    fn watch(&self) -> Option<&Watch> {
        let begun = self.watch.get_or_init(|| {
            let tells = self.tells.clone();
            let begun = Watch::begin(move |paths| {
                tells.send(paths).ok();
            });
            begun
                .inspect_err(|error| tracing::warn!(%error, "open files are not watched"))
                .ok()
        });
        begun.as_ref()
    }
}

impl Disk {
    pub fn stirred(&self) -> Option<Stirred> {
        let mut told = self.eye.told.lock().unwrap_or_else(PoisonError::into_inner);
        told.take()
    }

    pub fn look_now(&self) {
        if let Some(Some(watch)) = self.eye.watch.get() {
            watch.look_now();
        }
    }

    pub fn leave(&self, path: &Path) {
        if let Some(Some(watch)) = self.eye.watch.get() {
            watch.leave(path);
        }
    }

    pub(super) fn follows(&self, path: &Path, read: &Read) {
        let known = match read {
            Read::Text(sheet) => Some(&sheet.basis.stamp),
            Read::Shut(Shut::NotThere) => None,
            Read::Shut(_) => return,
        };
        self.follow(path, known);
    }

    pub fn follow(&self, path: &Path, known: Option<&Stamp>) {
        if let Some(watch) = self.eye.watch() {
            watch.follow(path, known);
        }
    }

    pub fn puts_aside(&self, path: &Path, basis: &Basis, text: &str) {
        basis.puts_aside(path, text, &self.kept);
    }

    pub fn looks(&self, path: &Path, ours: &str, basis: &Basis, known: Option<&Parting>) -> Looked {
        let now = match open_after(path, &basis.stamp) {
            Ok(None) => return Looked::AsItWas,
            Ok(Some(Found::Text(now))) => now,
            Ok(Some(Found::Missing)) => return Looked::Gone,
            Ok(Some(other)) => {
                return match Read::from(other) {
                    Read::Shut(shut) => Looked::Became(shut),
                    Read::Text(_) => Looked::AsItWas,
                };
            }
            Err(_) => return Looked::Became(Shut::Unreadable),
        };
        let came = match Parting::in_the_file(path, &now) {
            Some(parting) => {
                let road = parting.road(known, (ours, basis), &now);
                self.comes_to_a_merge((path, ours), parting, road, now)
            }
            None => {
                let met = basis.meets(path, ours, &now, &self.kept);
                Came::new(ours, now, met)
            }
        };
        Looked::Came(Box::new(came))
    }

    fn comes_to_a_merge(
        &self,
        (path, ours): (&Path, &str),
        parting: Parting,
        road: Road,
        now: Opened,
    ) -> Came {
        match road {
            Road::Nearer { from, mine } => {
                let met = Met {
                    overwritten: None,
                    ..from.meets(path, ours, &mine, &self.kept)
                };
                Came {
                    is_on_the_way: true,
                    ..Came::new(ours, mine, met)
                }
            }
            Road::Here(basis) => {
                let theirs = Opened {
                    text: Arc::clone(&parting.theirs),
                    ..now
                };
                let met = basis.meets(path, ours, &theirs, &self.kept);
                Came {
                    parting: Some(Arc::new(parting)),
                    stands_on: Some(basis),
                    ..Came::new(ours, theirs, met)
                }
            }
        }
    }
}
