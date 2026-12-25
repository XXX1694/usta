use std::collections::{HashMap, HashSet};
use std::ffi::OsString;
use std::fs;
use std::io;
use std::ops::Range;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant, SystemTime};

use ade_words as say;

use crate::apart;
use crate::basis::Basis;
use crate::open::{Found, open, open_after};
use crate::place::name_for_the_shelf;
use crate::stamp::{hex, sum};

mod held;
mod moving;
mod page;

use held::Held;
use page::{BASE, DRAFT, Page};

const LETTERS_OF_A_NAME: usize = 32;
const PAUSE: Duration = Duration::from_millis(500);
const LONGEST_WITHOUT: Duration = Duration::from_secs(2);
const LONGEST: Duration = Duration::from_secs(30 * 86_400);
const MOST_BYTES: u64 = 200 * 1024 * 1024;

pub struct Drafts {
    folder: PathBuf,
    is_private: fn(&Path) -> bool,
    turns: AtomicU64,
    latest: Mutex<HashMap<String, Turn>>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Turn(u64);

pub struct Draft<'a> {
    pub path: &'a Path,
    pub text: &'a str,
    pub basis: &'a Basis,
    pub cursors: &'a [Range<usize>],
}

#[derive(Debug)]
pub struct Left {
    pub path: PathBuf,
    pub text: String,
    pub basis: Basis,
    pub cursors: Vec<Range<usize>>,
    pub at: SystemTime,
    pub now: Now,
}

#[derive(Debug)]
pub enum Now {
    AsItWas,
    Changed(Found),
    Missing,
}

impl Drafts {
    pub fn new(folder: PathBuf, is_private: fn(&Path) -> bool) -> Self {
        Self {
            folder,
            is_private,
            turns: AtomicU64::new(1),
            latest: Mutex::default(),
        }
    }

    pub fn due(first_edit: Instant, last_edit: Instant) -> Instant {
        (last_edit + PAUSE).min(first_edit + LONGEST_WITHOUT)
    }

    pub fn next(&self) -> Turn {
        Turn(self.turns.fetch_add(1, Ordering::Relaxed))
    }

    pub fn keep(&self, turn: Turn, draft: &Draft<'_>) -> io::Result<bool> {
        let path = name_for_the_shelf(draft.path);
        let name = name_of(&path);
        let is_private = (self.is_private)(&path) || (self.is_private)(draft.path);
        if !is_private {
            apart::folder(&self.folder)?;
        }
        let mut held = self.hold();
        if !is_newer(&mut held.latest, &name, turn) {
            return Ok(true);
        }
        if is_private {
            self.remove(&name);
            return Ok(false);
        }
        page::write(&self.folder, &name, draft)?;
        Ok(true)
    }

    pub fn forget(&self, turn: Turn, path: &Path) {
        let name = name_of(&name_for_the_shelf(path));
        let mut held = self.hold();
        if is_newer(&mut held.latest, &name, turn) {
            self.remove(&name);
        }
    }

    fn forget_seen(&self, file: &Path, seen: &Page) {
        let held = self.hold();
        if !held.may_clear() {
            return;
        }
        if let Some(name) = file.file_stem().and_then(|name| name.to_str())
            && Page::read(file).is_some_and(|now| now.is_the_one(seen))
        {
            self.remove(name);
        }
    }

    pub fn of(&self, path: &Path) -> Option<Left> {
        self.look_at(&self.file_of(&name_of(&name_for_the_shelf(path))))
    }

    pub fn left(&self) -> Vec<Left> {
        let mut all: Vec<Left> = page::files(&self.folder, DRAFT)
            .iter()
            .filter_map(|file| self.look_at(file))
            .collect();
        all.sort_by_key(|left| std::cmp::Reverse(left.at));
        all
    }

    fn look_at(&self, file: &Path) -> Option<Left> {
        let page = {
            let _held = self.hold();
            Page::read(file)?
        };
        let found = match page.has_its_base {
            true => open_after(&page.path, &page.basis.stamp),
            false => open(&page.path).map(Some),
        };
        let is_on_the_disk = match &found {
            Ok(None) => *page.text == *page.basis.text,
            Ok(Some(Found::Text(now))) => *page.text == *now.text,
            _ => false,
        };
        if is_on_the_disk {
            self.forget_seen(file, &page);
            return None;
        }
        let now = match found {
            Ok(None) => Now::AsItWas,
            Ok(Some(Found::Missing)) | Err(_) => Now::Missing,
            Ok(Some(found)) => Now::Changed(found),
        };
        Some(Left {
            path: page.path,
            text: page.text,
            basis: page.basis,
            cursors: page.cursors,
            at: page.at,
            now,
        })
    }

    fn file_of(&self, name: &str) -> PathBuf {
        self.folder.join(name).with_extension(DRAFT)
    }

    pub fn tidy(&self, into_the_bin: impl Fn(&Path) -> io::Result<()>) -> usize {
        let held = self.hold();
        if !held.may_clear() {
            return 0;
        }
        let mut all: Vec<(SystemTime, PathBuf)> = page::files(&self.folder, DRAFT)
            .into_iter()
            .filter_map(|file| Some((fs::metadata(&file).ok()?.modified().ok()?, file)))
            .collect();
        all.sort_by_key(|(at, _)| std::cmp::Reverse(*at));
        let oldest = SystemTime::now() - LONGEST;
        let (mut bytes, mut thrown) = (0, 0);
        for (at, file) in all {
            bytes += page::size(&file);
            if (at < oldest || bytes > MOST_BYTES) && self.throw(&file, &into_the_bin).is_ok() {
                thrown += 1;
            }
        }
        self.sweep();
        thrown
    }

    fn throw(
        &self,
        file: &Path,
        into_the_bin: &impl Fn(&Path) -> io::Result<()>,
    ) -> io::Result<()> {
        let page = Page::read(file).ok_or(io::ErrorKind::InvalidData)?;
        let shelf = file.with_extension("thrown");
        apart::folder(&shelf)?;
        let named = shelf.join(name_in_the_bin(&page.path));
        let thrown = fs::write(&named, &page.text).and_then(|()| into_the_bin(&named));
        fs::remove_file(&named).ok();
        fs::remove_dir(&shelf).ok();
        thrown?;
        fs::remove_file(file)
    }

    fn sweep(&self) {
        let used: HashSet<PathBuf> = page::files(&self.folder, DRAFT)
            .iter()
            .filter_map(|file| page::base_of(file))
            .collect();
        for base in page::files(&self.folder, BASE) {
            if !used.contains(&base) {
                fs::remove_file(base).ok();
            }
        }
    }

    fn remove(&self, name: &str) {
        fs::remove_file(self.file_of(name)).ok();
        for base in page::bases_of(&self.folder, name) {
            fs::remove_file(base).ok();
        }
    }

    fn hold(&self) -> Held<'_> {
        held::hold(&self.latest, &self.folder)
    }
}

fn is_newer(latest: &mut HashMap<String, Turn>, name: &str, turn: Turn) -> bool {
    let known = latest.entry(name.to_owned()).or_insert(Turn(0));
    let is_newer = turn > *known;
    *known = turn.max(*known);
    is_newer
}

fn name_of(path: &Path) -> String {
    let mut name = hex(&sum(path.as_os_str().as_encoded_bytes()));
    name.truncate(LETTERS_OF_A_NAME);
    name
}

fn name_in_the_bin(path: &Path) -> OsString {
    let stem = path.file_stem().unwrap_or_default().to_string_lossy();
    let mut name = OsString::from(say::files::unsaved_name(&stem));
    if let Some(end) = path.extension() {
        name.push(".");
        name.push(end);
    }
    name
}
