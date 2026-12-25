mod looks;
mod recall;

use std::io;
use std::ops::Range;
use std::path::{Path, PathBuf};
use std::sync::{Arc, OnceLock};

use ade_files::{
    Access, Basis, Choice, Create, Draft, Drafts, Found, Kept, Left, Meeting, Now, Opened, Refused,
    Save, Saved, Spans, Taken, Torn, Turn, Why, at_start, create, meet, open, save,
};

use self::looks::Eye;
pub use self::looks::{Came, Looked, Stirred};
pub use self::recall::Recall;
use super::is_private;
use super::reasons::{Reason, Unsaved};

const KEPT: &str = "kept";
const DRAFTS: &str = "drafts";
const MOST_TRIES: usize = 8;

#[derive(Debug, Default)]
pub struct Begun {
    torn: Vec<Torn>,
    unsaved: Vec<PathBuf>,
}

pub struct Disk {
    home: PathBuf,
    kept: Kept,
    drafts: Drafts,
    begun: OnceLock<Begun>,
    eye: Eye,
}

#[derive(Debug)]
pub struct Sheet {
    pub text: Arc<str>,
    pub basis: Basis,
    pub access: Access,
    pub trouble: Option<Reason>,
    pub is_left: bool,
    pub is_private: bool,
    pub cursor: Range<usize>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Shut {
    Picture(Arc<[u8]>),
    NotText,
    TooLarge(u64),
    NotThere,
    Unreadable,
}

#[derive(Debug)]
pub enum Read {
    Text(Box<Sheet>),
    Shut(Shut),
}

pub struct Ask {
    pub path: PathBuf,
    pub text: Arc<str>,
    pub basis: Basis,
    pub is_gone: bool,
}

pub struct Done {
    pub asked: Arc<str>,
    pub basis: Basis,
    pub taken: Option<Taken>,
}

pub enum Wrote {
    Saved(Box<Done>),
    Refused(Reason),
}

impl From<Found> for Read {
    fn from(found: Found) -> Self {
        Read::Shut(match found {
            Found::Text(opened) => {
                return Read::Text(Box::new(Sheet {
                    text: Arc::clone(&opened.text),
                    basis: Basis::found(&opened),
                    access: opened.access,
                    trouble: None,
                    is_left: false,
                    is_private: opened.leads_to.as_deref().is_some_and(is_private),
                    cursor: 0..0,
                }));
            }
            Found::Picture(bytes) => Shut::Picture(bytes),
            Found::Binary(_) | Found::Folder | Found::Special => Shut::NotText,
            Found::TooLarge(bytes) => Shut::TooLarge(bytes),
            Found::Missing => Shut::NotThere,
        })
    }
}

impl Disk {
    pub fn at(home: &Path) -> Self {
        Self {
            home: home.to_owned(),
            kept: Kept::new(home.join(KEPT), is_private),
            drafts: Drafts::new(home.join(DRAFTS), is_private),
            begun: OnceLock::new(),
            eye: Eye::default(),
        }
    }

    pub fn begin(&self) -> &Begun {
        self.begun.get_or_init(|| {
            let no_bin_yet = |_: &Path| Err(io::ErrorKind::Unsupported.into());
            let found = at_start(&self.kept, &self.drafts, no_bin_yet);
            if !found.torn.is_empty() {
                let count = found.torn.len();
                tracing::warn!(count, "files were being written when Usta fell");
            }
            Begun {
                torn: found.torn,
                unsaved: found.left.into_iter().map(|left| left.path).collect(),
            }
        })
    }

    pub fn read(&self, path: &Path) -> Read {
        self.begin();
        let read = match self.drafts.of(path) {
            Some(left) => self.read_left(path, left),
            None => open(path).map_or(Read::Shut(Shut::Unreadable), Read::from),
        };
        self.follows(path, &read);
        read
    }

    pub fn read_afresh(&self, path: &Path) -> Option<Opened> {
        match open(path) {
            Ok(Found::Text(opened)) => Some(opened),
            _ => None,
        }
    }

    fn read_left(&self, path: &Path, left: Left) -> Read {
        let mut sheet = Sheet {
            text: left.text.into(),
            basis: left.basis,
            access: Access::Free,
            trouble: None,
            is_left: true,
            is_private: false,
            cursor: left.cursors.into_iter().next().unwrap_or_default(),
        };
        match left.now {
            Now::AsItWas => {}
            Now::Missing => sheet.trouble = Some(Reason::Gone),
            Now::Changed(Found::Text(now)) => {
                sheet.access = now.access;
                let edits = self.brought(path, &sheet.text, &sheet.basis, &now);
                match edits.and_then(|edits| Some((edits.apply(&sheet.text)?, edits))) {
                    Some((text, edits)) => {
                        let Range { start, end } = sheet.cursor;
                        sheet.cursor = edits.carry(start)..edits.carry(end);
                        sheet.text = text.into();
                        sheet.basis = Basis::found(&now);
                    }
                    None => sheet.trouble = Some(Reason::NotSaved(Unsaved::ChangedThere)),
                }
            }
            Now::Changed(other) => return other.into(),
        }
        Read::Text(Box::new(sheet))
    }

    fn brought(&self, path: &Path, ours: &str, basis: &Basis, now: &Opened) -> Option<Spans> {
        match basis.meets(path, ours, now, &self.kept).meeting {
            Meeting::Same => Some(Spans::default()),
            Meeting::Theirs(edits) | Meeting::Both(edits) => Some(edits),
            Meeting::Clash(_) => None,
        }
    }

    pub fn write(&self, ask: Ask) -> Wrote {
        let Ask {
            path,
            text: asked,
            mut basis,
            mut is_gone,
        } = ask;
        let mut text = Arc::clone(&asked);
        for _ in 0..MOST_TRIES {
            let refused = match self.put(&path, &text, &basis, is_gone) {
                Ok(Saved { stamp, taken }) => {
                    let basis = basis.saved(text, stamp);
                    return Wrote::Saved(Box::new(Done {
                        asked,
                        basis,
                        taken,
                    }));
                }
                Err(refused) => refused,
            };
            let now = match refused {
                Refused::Changed(found) => match *found {
                    Found::Text(now) => now,
                    _ => return Wrote::Refused(Reason::NotSaved(Unsaved::WriteFailed)),
                },
                refused => return Wrote::Refused(told(&refused)),
            };
            let edits = self.brought(&path, &text, &basis, &now);
            let Some(joined) = edits.and_then(|edits| edits.apply(&text)) else {
                break;
            };
            text = joined.into();
            basis = Basis::found(&now);
            is_gone = false;
        }
        Wrote::Refused(Reason::NotSaved(Unsaved::ChangedThere))
    }

    fn put(&self, path: &Path, text: &str, basis: &Basis, is_gone: bool) -> Result<Saved, Refused> {
        if is_gone {
            let ask = Create {
                path,
                text,
                form: &basis.form,
                like: Some(&basis.stamp),
            };
            let stamp = create(&ask, &self.kept)?;
            return Ok(Saved { stamp, taken: None });
        }
        let ask = Save {
            path,
            text,
            form: &basis.form,
            over: &basis.stamp,
            in_place: false,
        };
        save(&ask, &self.kept)
    }

    pub fn next_turn(&self) -> Turn {
        self.drafts.next()
    }

    pub fn keep(&self, turn: Turn, draft: &Draft<'_>) -> bool {
        self.drafts.keep(turn, draft).unwrap_or_else(|error| {
            tracing::warn!(%error, "an unsaved text was not kept");
            false
        })
    }

    pub fn forget(&self, turn: Turn, path: &Path) {
        self.drafts.forget(turn, path);
    }
}

fn told(refused: &Refused) -> Reason {
    if let Refused::Failed(error) = refused {
        tracing::warn!(%error, "a file was not written");
    }
    Reason::NotSaved(match refused {
        Refused::Gone => return Reason::Gone,
        Refused::NoSpace => Unsaved::DiskFull,
        Refused::OnlyRead(Why::Locked) => Unsaved::Locked,
        Refused::OnlyRead(Why::NoPermission) => Unsaved::NoAccess,
        Refused::Changed(_) => Unsaved::ChangedThere,
        Refused::OnlyRead(Why::NotUtf8(_)) | Refused::Failed(_) => Unsaved::WriteFailed,
    })
}

pub fn came_late(basis: &Basis, taken: &Taken, ours: &str) -> Option<String> {
    let late = taken.late().ok()??;
    if late.text.is_empty() {
        return None;
    }
    with_every_line(basis.meets_late(ours, &late)?, ours)
}

pub fn catch_up(asked: &str, now: &str, written: &str) -> Option<Spans> {
    if asked == written {
        return None;
    }
    let text = with_every_line(meet(asked, now, written), now)?;
    Some(Spans::between(now, &text))
}

fn with_every_line(meeting: Meeting, ours: &str) -> Option<String> {
    match meeting {
        Meeting::Same => None,
        Meeting::Theirs(edits) | Meeting::Both(edits) => edits.apply(ours),
        Meeting::Clash(clash) => clash.resolved(&vec![Choice::Both; clash.places().count()]),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_was_typed_during_a_save_stands_beside_what_the_save_brought() {
        for (asked, now, written, wanted) in [
            ("a\nb\nc\n", "a\nb\nc\n", "a\nb\nc\n", None),
            ("a\nb\nc\n", "a\nb\nc\nd\n", "a\nb\nc\n", None),
            (
                "a\nb\nc\n",
                "a\nb\nc\n",
                "his\na\nb\nc\n",
                Some("his\na\nb\nc\n"),
            ),
            (
                "a\nb\nc\n",
                "a\nb\nc\nd\n",
                "his\na\nb\nc\n",
                Some("his\na\nb\nc\nd\n"),
            ),
            (
                "a\nb\nc\n",
                "a\nmine\nc\n",
                "a\nhis\nc\n",
                Some("a\nmine\nhis\nc\n"),
            ),
        ] {
            let edits = catch_up(asked, now, written);
            let found = edits.map(|edits| edits.apply(now).unwrap());
            assert_eq!(found.as_deref(), wanted, "{now:?} and {written:?}");
        }
    }
}
