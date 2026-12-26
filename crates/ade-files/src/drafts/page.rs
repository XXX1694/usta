use std::fs::{self, File};
use std::io::{self, Write as _};
use std::ops::Range;
use std::os::unix::fs::OpenOptionsExt as _;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use serde::{Deserialize, Serialize};

use super::Draft;
use crate::basis::{Basis, Told};
use crate::flush::to_the_disk;
use crate::stamp::{hex, sum};

pub(super) const DRAFT: &str = "draft";
pub(super) const BASE: &str = "base";
const NEW: &str = "new";
const LETTERS_OF_A_SUM: usize = 16;
const ONLY_MINE: u32 = 0o600;

#[derive(Serialize, Deserialize)]
struct Head {
    path: PathBuf,
    basis: Told,
    base: String,
    cursors: Vec<Range<usize>>,
    at: SystemTime,
}

pub(super) struct Page {
    pub(super) path: PathBuf,
    pub(super) text: String,
    pub(super) basis: Basis,
    pub(super) has_its_base: bool,
    pub(super) cursors: Vec<Range<usize>>,
    pub(super) at: SystemTime,
}

pub(super) fn write(folder: &Path, name: &str, draft: &Draft<'_>) -> io::Result<()> {
    let known = name_of_the_text(&draft.basis.text);
    let base = format!("{name}-{known}.{BASE}");
    if !folder.join(&base).exists() {
        replace(&folder.join(&base), &[draft.basis.text.as_bytes()])?;
    }
    let head = Head {
        path: draft.path.to_owned(),
        basis: draft.basis.told(),
        base: base.clone(),
        cursors: draft.cursors.to_vec(),
        at: SystemTime::now(),
    };
    let head = serde_json::to_vec(&head)?;
    let page = folder.join(name).with_extension(DRAFT);
    replace(&page, &[&head, b"\n", draft.text.as_bytes()])?;
    for old in bases_of(folder, name) {
        if !old.ends_with(&base) {
            fs::remove_file(old).ok();
        }
    }
    Ok(())
}

fn name_of_the_text(text: &str) -> String {
    let mut name = hex(&sum(text.as_bytes()));
    name.truncate(LETTERS_OF_A_SUM);
    name
}

fn replace(path: &Path, parts: &[&[u8]]) -> io::Result<()> {
    let fresh = path.with_extension(NEW);
    let mut file = File::options()
        .write(true)
        .create(true)
        .truncate(true)
        .mode(ONLY_MINE)
        .open(&fresh)?;
    let written = parts
        .iter()
        .try_for_each(|part| file.write_all(part))
        .and_then(|()| to_the_disk(&file))
        .and_then(|()| fs::rename(&fresh, path));
    if written.is_err() {
        fs::remove_file(&fresh).ok();
    }
    written
}

impl Page {
    pub(super) fn is_the_one(&self, other: &Self) -> bool {
        self.at == other.at && self.text == other.text
    }

    pub(super) fn read(file: &Path) -> Option<Self> {
        let whole = fs::read_to_string(file).ok()?;
        let (head, text) = whole.split_once('\n')?;
        let head: Head = serde_json::from_str(head).ok()?;
        let base = fs::read_to_string(file.with_file_name(&head.base)).ok();
        let base = base.filter(|base| head.base.contains(&name_of_the_text(base)));
        Some(Self {
            path: head.path,
            text: text.to_owned(),
            has_its_base: base.is_some(),
            basis: Basis::again(head.basis, base.unwrap_or_default()),
            cursors: head.cursors,
            at: head.at,
        })
    }
}

fn head_of(file: &Path) -> Option<Head> {
    use std::io::{BufRead as _, BufReader};

    let mut line = Vec::new();
    BufReader::new(File::open(file).ok()?)
        .read_until(b'\n', &mut line)
        .ok()?;
    serde_json::from_slice(&line).ok()
}

pub(super) fn path_of(file: &Path) -> Option<PathBuf> {
    Some(head_of(file)?.path)
}

pub(super) fn carry(
    folder: &Path,
    (was, file): (&str, &Path),
    (name, path): (&str, &Path),
) -> io::Result<()> {
    let whole = fs::read_to_string(file)?;
    let (head, text) = whole.split_once('\n').ok_or(io::ErrorKind::InvalidData)?;
    let head: Head = serde_json::from_str(head)?;
    let base = head.base.replacen(was, name, 1);
    if base != head.base {
        fs::copy(folder.join(&head.base), folder.join(&base)).ok();
    }
    let head = Head {
        path: path.to_owned(),
        base,
        ..head
    };
    let head = serde_json::to_vec(&head)?;
    let page = folder.join(name).with_extension(DRAFT);
    replace(&page, &[&head, b"\n", text.as_bytes()])
}

pub(super) fn base_of(file: &Path) -> Option<PathBuf> {
    Some(file.with_file_name(head_of(file)?.base))
}

pub(super) fn size(file: &Path) -> u64 {
    let size = |path: &Path| fs::metadata(path).map_or(0, |known| known.len());
    size(file) + base_of(file).map_or(0, |base| size(&base))
}

pub(super) fn bases_of(folder: &Path, name: &str) -> Vec<PathBuf> {
    let mut all = files(folder, BASE);
    all.retain(|file| {
        let known = file.file_name().and_then(|known| known.to_str());
        known.is_some_and(|known| known.starts_with(name))
    });
    all
}

pub(super) fn files(folder: &Path, end: &str) -> Vec<PathBuf> {
    let inside = fs::read_dir(folder).into_iter().flatten().flatten();
    inside
        .map(|entry| entry.path())
        .filter(|path| path.extension().is_some_and(|known| known == end))
        .collect()
}
