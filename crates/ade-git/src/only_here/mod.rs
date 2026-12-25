pub(crate) mod brought;
mod made;
mod nested;

use std::ffi::OsStr;
use std::fs::{self, File, Metadata};
use std::io::{ErrorKind, Read as _};
use std::os::unix::ffi::OsStrExt as _;
use std::path::{Path, PathBuf};

pub use self::brought::bases_are_given;
use self::brought::{Brought, Moment};
pub(crate) use self::made::is_a_build_git_ignores;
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
    pub builds: Vec<String>,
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
    is_told_by_git: bool,
    brought: Brought,
}

impl<'a> Sieve<'a> {
    pub(crate) fn new(project: &'a Path, slot: &'a Path, brought: Brought) -> Self {
        Self {
            project,
            slot,
            is_told_by_git: fs::symlink_metadata(slot.join(REPOSITORY)).is_ok(),
            brought,
        }
    }

    pub(crate) fn finds_any(&self) -> Result<bool, GitError> {
        Ok(self.entries()?.iter().any(|path| self.keeps(path)))
    }

    pub(crate) fn brought_it_so(&self, path: &Path) -> bool {
        self.brought.holds_a_file(path, &self.slot.join(path))
    }

    pub(crate) fn keeps(&self, path: &Path) -> bool {
        match self.is_a_build(path) {
            true => !nested::with_work_in(&self.slot.join(path)).is_empty(),
            false => self.sift(path).files > 0,
        }
    }

    pub(crate) fn finds(&self) -> Result<OnlyHere, GitError> {
        let entries = self.entries()?;
        let (builds, others): (Vec<PathBuf>, Vec<PathBuf>) =
            entries.into_iter().partition(|path| self.is_a_build(path));
        let inside = builds
            .iter()
            .flat_map(|build| nested::with_work_in(&self.slot.join(build)))
            .filter_map(|place| place.strip_prefix(self.slot).ok().map(Path::to_path_buf));
        let mut found: Vec<Own> = others
            .into_iter()
            .chain(inside)
            .filter_map(|path| self.own(&path))
            .collect();
        found.sort_by_cached_key(|own| (!is_private(&own.path), own.path.to_lowercase()));
        let builds = builds
            .iter()
            .map(|path| path.to_string_lossy().into_owned());
        Ok(OnlyHere {
            found,
            builds: builds.collect(),
        })
    }

    fn entries(&self) -> Result<Vec<PathBuf>, GitError> {
        match self.is_told_by_git {
            true => ignored(self.slot),
            false => everything(self.slot),
        }
    }

    fn is_a_build(&self, path: &Path) -> bool {
        let place = self.slot.join(path);
        self.is_told_by_git && is_folder(&place) && made::is_a_build_git_ignores(&place)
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
            true if made::is_surely_a_build(path) => self.sift_build(&place),
            true => self.sift_folder(path, &place),
            false if self.is_replaceable(path, &place, &meta) => Sifted::nothing(false),
            false => Sifted::one(path, Some(&meta)),
        }
    }

    fn sift_build(&self, place: &Path) -> Sifted {
        let mut all = Sifted::nothing(false);
        for repository in nested::with_work_in(place) {
            if let Ok(path) = repository.strip_prefix(self.slot) {
                all.add(self.sift_folder(path, &repository));
            }
        }
        all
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
            true => made::is_a_build_git_ignores(place),
            false => made::is_file(place),
        };
        is_made
            || self.brought.holds_untouched(path, place, meta)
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
    let only_holds_others: Vec<bool> = paths
        .iter()
        .zip(paths.iter().skip(1))
        .map(|(path, next)| next.starts_with(path))
        .collect();
    let mut is_a_frame = only_holds_others.into_iter();
    paths.retain(|_| !is_a_frame.next().unwrap_or_default());
    Ok(paths)
}

fn everything(folder: &Path) -> Result<Vec<PathBuf>, GitError> {
    let mut paths = Vec::new();
    for entry in fs::read_dir(folder)? {
        paths.push(PathBuf::from(entry?.file_name()));
    }
    paths.sort_unstable();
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
