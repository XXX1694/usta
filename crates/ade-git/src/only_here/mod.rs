pub(crate) mod brought;
mod made;

use std::ffi::OsStr;
use std::fs::{self, File, Metadata};
use std::io::{ErrorKind, Read as _};
use std::os::unix::ffi::OsStrExt as _;
use std::path::{Path, PathBuf};

use self::brought::{Brought, Moment};
use crate::error::GitError;
use crate::private::is_private;
use crate::run::Git;

const COMPARED_AT_ONCE: usize = 64 * 1024;
const REPOSITORY: &str = ".git";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Own {
    pub path: String,
    pub files: usize,
    pub bytes: u64,
    pub is_folder: bool,
    touched: Option<Moment>,
    moves_as: Vec<PathBuf>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct OnlyHere {
    pub found: Vec<Own>,
}

impl OnlyHere {
    pub fn is_empty(&self) -> bool {
        self.found.is_empty()
    }

    pub fn files(&self) -> usize {
        self.found.iter().map(|own| own.files).sum()
    }

    pub fn bytes(&self) -> u64 {
        self.found.iter().map(|own| own.bytes).sum()
    }

    pub(crate) fn paths(&self) -> Vec<String> {
        self.found.iter().map(|own| own.path.clone()).collect()
    }

    pub(crate) fn move_to(&self, slot: &Path, place: &Path) -> Result<(), GitError> {
        for path in self.found.iter().flat_map(|own| &own.moves_as) {
            let target = place.join(path);
            if let Some(above) = target.parent() {
                fs::create_dir_all(above)?;
            }
            fs::rename(slot.join(path), target)?;
        }
        Ok(())
    }
}

struct Sifted {
    files: usize,
    bytes: u64,
    touched: Option<Moment>,
    first: Option<PathBuf>,
    moves_as: Vec<PathBuf>,
    is_whole: bool,
}

impl Sifted {
    fn nothing(is_whole: bool) -> Self {
        Self {
            files: 0,
            bytes: 0,
            touched: None,
            first: None,
            moves_as: Vec::new(),
            is_whole,
        }
    }

    fn one(path: &Path, meta: Option<&Metadata>) -> Self {
        Self {
            files: 1,
            bytes: meta.map_or(0, Metadata::len),
            touched: meta.and_then(Moment::touched),
            first: Some(path.to_path_buf()),
            moves_as: vec![path.to_path_buf()],
            is_whole: true,
        }
    }

    fn add(&mut self, other: Self) {
        self.files += other.files;
        self.bytes = self.bytes.saturating_add(other.bytes);
        self.touched = self.touched.max(other.touched);
        self.first = self.first.take().or(other.first);
        self.moves_as.extend(other.moves_as);
        self.is_whole &= other.is_whole;
    }
}

pub(crate) struct Sieve<'a> {
    project: &'a Path,
    slot: &'a Path,
    brought: Brought,
}

impl<'a> Sieve<'a> {
    pub(crate) fn new(project: &'a Path, slot: &'a Path, brought: Brought) -> Self {
        Self {
            project,
            slot,
            brought,
        }
    }

    pub(crate) fn finds_any(&self) -> Result<bool, GitError> {
        let ignored = ignored(self.slot)?;
        Ok(ignored.iter().any(|path| self.sift(path).files > 0))
    }

    pub(crate) fn finds(&self) -> Result<OnlyHere, GitError> {
        let mut found: Vec<Own> = ignored(self.slot)?
            .iter()
            .filter_map(|path| self.own(path))
            .collect();
        found.sort_by_cached_key(|own| (!is_private(&own.path), own.path.to_lowercase()));
        Ok(OnlyHere { found })
    }

    fn own(&self, path: &Path) -> Option<Own> {
        let sifted = self.sift(path);
        let shown = match (sifted.files, sifted.moves_as.as_slice()) {
            (0, _) => return None,
            (1, _) => sifted.first.as_deref().unwrap_or(path),
            (_, [only]) => only,
            _ => path,
        };
        Some(Own {
            path: shown.to_string_lossy().into_owned(),
            files: sifted.files,
            bytes: sifted.bytes,
            is_folder: is_folder(&self.slot.join(shown)),
            touched: sifted.touched,
            moves_as: sifted.moves_as,
        })
    }

    fn sift(&self, path: &Path) -> Sifted {
        let place = self.slot.join(path);
        let meta = match fs::symlink_metadata(&place) {
            Ok(meta) => meta,
            Err(error) if error.kind() == ErrorKind::NotFound => return Sifted::nothing(true),
            Err(_) => return Sifted::one(path, None),
        };
        match meta.is_dir() {
            true if made::is_folder(path) => Sifted::nothing(false),
            true => self.sift_folder(path, &place),
            false if self.is_replaceable(path, &place, &meta) => Sifted::nothing(false),
            false => Sifted::one(path, Some(&meta)),
        }
    }

    fn sift_folder(&self, path: &Path, place: &Path) -> Sifted {
        let Ok(entries) = fs::read_dir(place) else {
            return Sifted::one(path, None);
        };
        let mut all = Sifted::nothing(true);
        let mut is_repository = false;
        for entry in entries.flatten() {
            let name = entry.file_name();
            is_repository |= name == REPOSITORY;
            all.add(self.sift(&path.join(name)));
        }
        all.is_whole |= is_repository && all.files > 0;
        if all.is_whole && all.files > 0 {
            all.moves_as = vec![path.to_path_buf()];
        }
        all
    }

    fn is_replaceable(&self, path: &Path, place: &Path, meta: &Metadata) -> bool {
        let is_made = match meta.is_symlink() {
            true => made::is_folder(path),
            false => made::is_file(place),
        };
        is_made
            || self.brought.holds_untouched(path, meta)
            || is_same(place, meta, &self.project.join(path))
    }
}

fn is_folder(place: &Path) -> bool {
    fs::symlink_metadata(place).is_ok_and(|meta| meta.is_dir())
}

fn ignored(slot: &Path) -> Result<Vec<PathBuf>, GitError> {
    let listing = Git::at(slot).run(&[
        "ls-files",
        "--others",
        "--ignored",
        "--exclude-standard",
        "--directory",
        "-z",
    ])?;
    let mut paths: Vec<PathBuf> = listing
        .split(|byte| *byte == 0)
        .map(|entry| entry.strip_suffix(b"/").unwrap_or(entry))
        .filter(|entry| !entry.is_empty())
        .map(|entry| PathBuf::from(OsStr::from_bytes(entry)))
        .collect();
    paths.sort_unstable();
    paths.dedup_by(|path, above| path.starts_with(above));
    Ok(paths)
}

fn is_same(own: &Path, meta: &Metadata, other: &Path) -> bool {
    let Ok(known) = fs::symlink_metadata(other) else {
        return false;
    };
    if meta.is_symlink() || known.is_symlink() {
        let leads = fs::read_link(own).ok();
        return leads.is_some() && leads == fs::read_link(other).ok();
    }
    known.is_file()
        && meta.is_file()
        && known.len() == meta.len()
        && says_the_same(own, other).unwrap_or(false)
}

fn says_the_same(one: &Path, other: &Path) -> std::io::Result<bool> {
    let (mut one, mut other) = (File::open(one)?, File::open(other)?);
    let mut here = vec![0; COMPARED_AT_ONCE];
    let mut there = vec![0; COMPARED_AT_ONCE];
    loop {
        let read = one.read(&mut here)?;
        if read == 0 {
            return Ok(other.read(&mut there)? == 0);
        }
        if let Err(error) = other.read_exact(&mut there[..read]) {
            return match error.kind() {
                ErrorKind::UnexpectedEof => Ok(false),
                _ => Err(error),
            };
        }
        if here[..read] != there[..read] {
            return Ok(false);
        }
    }
}
