mod looks;
pub(crate) mod past;
mod recall;

use std::io;
use std::ops::Range;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, OnceLock, PoisonError};

use ade_files::{
    Access, Basis, Choice, Create, Draft, Drafts, Found, Kept, Left, Many, Meeting, Now, Opened,
    Planned, Refused, Save, Saved, Spans, Taken, Torn, Turn, Why, at_start, create, meet, open,
    put_back, save, write_all,
};

use gpui_kit::component::input::Rope;

use self::looks::Eye;
pub use self::looks::{Came, Looked, Stirred};
pub use self::recall::Recall;
use super::is_private;
use super::parting::Parting;
use super::reasons::{Reason, Unsaved};

const KEPT: &str = "kept";
const DRAFTS: &str = "drafts";
const AT_ONCE: usize = 256 * 1024;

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
            Some(left) => read_left(left),
            None => open(path).map_or(Read::Shut(Shut::Unreadable), |found| {
                read_parted(path, &found).unwrap_or_else(|| Read::from(found))
            }),
        };
        self.follows(path, &read);
        read
    }

    pub fn read_afresh(&self, path: &Path) -> Option<Opened> {
        match open(path) {
            Ok(Found::Text(opened)) => Some(Parting::mine_in(path, opened)),
            _ => None,
        }
    }

    pub fn write(&self, ask: &Ask) -> Wrote {
        match self.put(&ask.path, &ask.text, &ask.basis, ask.is_gone) {
            Ok(Saved { stamp, taken }) => Wrote::Saved(Box::new(Done {
                basis: ask.basis.saved(Arc::clone(&ask.text), stamp),
                taken,
            })),
            Err(refused) => Wrote::Refused(told(&refused)),
        }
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

    pub fn has_unsaved_under(&self, place: &Path) -> bool {
        self.drafts.has_any_under(place)
    }

    pub fn goes_along(&self, from: &Path, to: &Path) {
        if let Err(error) = self.drafts.go_along(from, to) {
            tracing::warn!(%error, "an unsaved text did not go with its file");
        }
    }
}

impl Disk {
    pub fn writes_many(&self, planned: Vec<Planned>) -> Many {
        write_all(planned, &self.kept)
    }

    pub fn gives_way(&self, many: &Mutex<Many>) -> Vec<PathBuf> {
        let mut many = many.lock().unwrap_or_else(PoisonError::into_inner);
        many.gives_way_to_the_late(&self.kept)
    }

    pub fn puts_many_back(&self, many: &Mutex<Many>) -> (Vec<PathBuf>, Vec<PathBuf>) {
        let mut many = many.lock().unwrap_or_else(PoisonError::into_inner);
        let written = std::mem::take(&mut many.written);
        let back = put_back(written, &self.kept);
        let stuck = back.stuck.iter().map(|written| written.path().to_owned());
        let stuck = stuck.collect();
        many.written = back.stuck;
        (back.left, stuck)
    }
}

fn read_parted(path: &Path, found: &Found) -> Option<Read> {
    let Found::Text(opened) = found else {
        return None;
    };
    let parting = Parting::in_the_file(path, opened)?;
    Some(Read::Text(Box::new(Sheet {
        text: Arc::clone(&parting.ours),
        basis: parting.basis(opened),
        access: opened.access,
        trouble: Some(Reason::NotSaved(Unsaved::ChangedThere)),
        is_left: false,
        is_private: opened.leads_to.as_deref().is_some_and(is_private),
        cursor: 0..0,
    })))
}

fn read_left(left: Left) -> Read {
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
            sheet.trouble = Some(Reason::NotSaved(Unsaved::ChangedThere));
        }
        Now::Changed(_) => sheet.trouble = Some(Reason::NotSaved(Unsaved::ChangedThere)),
    }
    Read::Text(Box::new(sheet))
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

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NotNow;

pub enum Late {
    Nothing,
    Lines(String),
    TooMuch(Box<Opened>),
}

pub fn came_late(basis: &Basis, taken: &Taken, ours: &str) -> Late {
    let late = match taken.late() {
        Ok(Some(late)) if !late.text.is_empty() => late,
        _ => return Late::Nothing,
    };
    match basis.meets_late(ours, &late) {
        None => Late::Nothing,
        Some(Meeting::Clash(clash)) if clash.is_whole() && is_a_lot(ours) => {
            Late::TooMuch(Box::new(late))
        }
        Some(meeting) => with_every_line(meeting, ours).map_or(Late::Nothing, Late::Lines),
    }
}

pub fn is_a_lot(text: &str) -> bool {
    text.len() > AT_ONCE
}

pub fn is_a_lot_of(text: &Rope) -> bool {
    text.len() > AT_ONCE
}

pub fn catch_up(asked: &str, now: &str, written: &str) -> Result<Option<Spans>, NotNow> {
    if asked == written {
        return Ok(None);
    }
    if asked == now {
        return Ok(Some(Spans::between(now, written)));
    }
    if is_a_lot(now) || is_a_lot(written) {
        return Err(NotNow);
    }
    let text = with_every_line(meet(asked, now, written), now);
    Ok(text.map(|text| Spans::between(now, &text)))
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
            let edits = catch_up(asked, now, written).unwrap();
            let found = edits.map(|edits| edits.apply(now).unwrap());
            assert_eq!(found.as_deref(), wanted, "{now:?} and {written:?}");
        }
        let large = "line\n".repeat(AT_ONCE);
        let (now, written) = (format!("mine\n{large}"), format!("{large}his\n"));
        assert_eq!(catch_up(&large, &now, &written), Err(NotNow));
        assert!(catch_up(&large, &large, &written).unwrap().is_some());
    }

    #[test]
    fn an_unsaved_text_is_shown_when_its_file_became_a_picture() {
        let room = tempfile::tempdir().unwrap();
        let path = room.path().join("a.txt");
        std::fs::write(&path, "one\n").unwrap();
        let disk = Disk::at(&room.path().join("data"));
        let Read::Text(sheet) = disk.read(&path) else {
            panic!("it is a text");
        };
        let draft = Draft {
            path: &path,
            text: "mine\n",
            basis: &sheet.basis,
            cursors: &[],
        };
        assert!(disk.keep(disk.next_turn(), &draft));
        std::fs::write(&path, b"\x89PNG\r\n\x1a\n\0\0").unwrap();
        let Read::Text(sheet) = disk.read(&path) else {
            panic!("the text of the person is hidden");
        };
        assert_eq!(&*sheet.text, "mine\n");
        let told = Reason::NotSaved(Unsaved::ChangedThere);
        assert_eq!(sheet.trouble, Some(told));
    }
}
