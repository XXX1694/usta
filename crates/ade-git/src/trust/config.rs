use std::collections::{HashSet, VecDeque};
use std::fs::{self, Metadata};
use std::io::ErrorKind;
use std::os::unix::fs::MetadataExt as _;
use std::path::{Path, PathBuf};

use gix::bstr::{BStr, ByteSlice as _};
use gix::config::file::Metadata as About;
use gix::config::{File, Source};

use super::usual::{self, Setting};
use super::{FolderCommand, Place};
use crate::error::GitError;

const CONFIG: &str = "config";
const OF_THE_WORKTREE: &str = "config.worktree";
const INDEX: &str = "index";
const INCLUDES: [&str; 2] = ["include", "includeif"];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Stamp([i64; 4], [u64; 3]);

impl Stamp {
    fn of(path: &Path) -> Option<Self> {
        let known: Metadata = fs::metadata(path).ok()?;
        let times = [
            known.mtime(),
            known.mtime_nsec(),
            known.ctime(),
            known.ctime_nsec(),
        ];
        Some(Self(times, [known.dev(), known.ino(), known.len()]))
    }
}

#[derive(Clone, Debug, Default)]
pub(super) struct Known {
    pub(super) commands: Vec<FolderCommand>,
    pub(super) unread_index: Option<PathBuf>,
}

#[derive(Debug, Default)]
pub(super) struct Found {
    pub(super) told: Known,
    seen: Vec<(PathBuf, Option<Stamp>)>,
}

struct Module {
    name: String,
    place: Place,
}

pub(super) fn read(place: &Place) -> Result<Found, GitError> {
    let mut found = Found::default();
    let own = Module {
        name: String::new(),
        place: place.clone(),
    };
    let (mut ahead, mut known) = (VecDeque::from([own]), HashSet::new());
    while let Some(module) = ahead.pop_front() {
        if !known.insert(module.place.git_dir.clone()) {
            continue;
        }
        let elsewhere = found.takes_in(&module)?;
        let work_dirs: Vec<PathBuf> = module.place.work_dir.iter().cloned().collect();
        let work_dirs = work_dirs.into_iter().chain(elsewhere);
        let inside = found.modules_in(&module.place.git_dir.join(INDEX));
        for work_dir in work_dirs {
            for path in &inside {
                ahead.extend(found.module(&module.name, &work_dir, path));
            }
        }
    }
    Ok(found)
}

impl Found {
    pub(super) fn still_stands(&self) -> bool {
        let mut seen = self.seen.iter();
        seen.all(|(path, stamp)| Stamp::of(path) == *stamp)
    }

    fn looks_at(&mut self, path: &Path) {
        self.seen.push((path.to_path_buf(), Stamp::of(path)));
    }

    fn takes_in(&mut self, module: &Module) -> Result<Option<PathBuf>, GitError> {
        let place = &module.place;
        let own = [
            place.common.join(CONFIG),
            place.git_dir.join(OF_THE_WORKTREE),
        ];
        let (mut ahead, mut known) = (VecDeque::from(own), HashSet::new());
        let mut elsewhere = None;
        while let Some(path) = ahead.pop_front() {
            if !known.insert(path.clone()) {
                continue;
            }
            self.looks_at(&path);
            for (setting, value) in settings_in(&path)? {
                if INCLUDES.contains(&setting.section.as_str()) && setting.key == "path" {
                    match included(&path, &value) {
                        Some(next) => ahead.push_back(next),
                        None => self.adds(module, &setting, value),
                    }
                } else if setting.is("core", "worktree") {
                    elsewhere = Some(place.git_dir.join(&value));
                } else if usual::brings_a_command(&setting, &value, place) {
                    self.adds(module, &setting, value);
                }
            }
        }
        Ok(elsewhere)
    }

    fn adds(&mut self, module: &Module, setting: &Setting, runs: String) {
        let command = FolderCommand {
            module: module.name.clone(),
            name: setting.to_string(),
            runs,
        };
        if !self.told.commands.contains(&command) {
            self.told.commands.push(command);
        }
    }

    fn modules_in(&mut self, index: &Path) -> Vec<String> {
        self.looks_at(index);
        if !index.exists() {
            return Vec::new();
        }
        let sha1 = gix::hash::Kind::Sha1;
        let Ok(read) = gix::index::File::at(index, sha1, true, Default::default()) else {
            self.told.unread_index = Some(index.to_path_buf());
            return Vec::new();
        };
        let modules = read.entries().iter().filter(|it| it.mode.is_submodule());
        modules.map(|it| text(it.path(&read))).collect()
    }

    fn module(&mut self, outer: &str, work_dir: &Path, path: &str) -> Option<Module> {
        let checked_out = work_dir.join(path);
        self.looks_at(&checked_out.join(".git"));
        Some(Module {
            name: match outer {
                "" => path.to_owned(),
                outer => format!("{outer}/{path}"),
            },
            place: Place::checked_out_at(checked_out)?,
        })
    }
}

fn settings_in(path: &Path) -> Result<Vec<(Setting, String)>, GitError> {
    let bytes = match fs::read(path) {
        Ok(bytes) => bytes,
        Err(error) if is_absent(error.kind()) => return Ok(Vec::new()),
        Err(error) => return Err(error.into()),
    };
    let about = About::from(Source::Local);
    let read = File::from_bytes_no_includes(&bytes, about, Default::default())?;
    let mut settings = Vec::new();
    for section in read.sections() {
        let header = section.header();
        let names: HashSet<String> = section.value_names().collect();
        for name in names {
            let setting = Setting {
                section: text(header.name()).to_lowercase(),
                subsection: header.subsection_name().map(text),
                key: name.to_lowercase(),
            };
            let values = section.values(&name).into_iter();
            settings.extend(values.map(|value| (setting.clone(), text(value.as_bstr()))));
        }
    }
    settings.sort_by(|(one, _), (other, _)| one.cmp(other));
    Ok(settings)
}

fn is_absent(kind: ErrorKind) -> bool {
    matches!(
        kind,
        ErrorKind::NotFound | ErrorKind::NotADirectory | ErrorKind::IsADirectory
    )
}

fn included(from: &Path, told: &str) -> Option<PathBuf> {
    if let Some(rest) = told.strip_prefix("~/") {
        return std::env::home_dir().map(|home| home.join(rest));
    }
    let is_plain = !told.is_empty() && !told.starts_with('~') && !told.starts_with("%(");
    is_plain.then(|| from.with_file_name("").join(told))
}

fn text(bytes: &BStr) -> String {
    bytes.to_str_lossy().into_owned()
}
