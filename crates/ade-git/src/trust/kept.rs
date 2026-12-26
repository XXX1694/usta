use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::fs;
use std::io::{self, Write as _};
use std::path::{Path, PathBuf};
use std::sync::{Mutex, PoisonError, RwLock};

use ade_core::disk;
use sha2::{Digest as _, Sha256};

use super::FolderCommand;

const FILE: &str = "trusted-folders.json";
const OF_A_PROJECT: &str = ".git";
const HALF: &str = "trusted-folders.json.part";

type Folders = BTreeMap<String, BTreeSet<String>>;

static HOME: RwLock<Option<PathBuf>> = RwLock::new(None);
static SAID: Mutex<Folders> = Mutex::new(Folders::new());

pub fn keep_trust_in(home: &Path) {
    let mut kept = HOME.write().unwrap_or_else(PoisonError::into_inner);
    *kept = Some(home.to_path_buf());
}

pub(super) fn unanswered(folder: &Path, commands: Vec<FolderCommand>) -> Vec<FolderCommand> {
    let folder = named(folder);
    let said = SAID.lock().unwrap_or_else(PoisonError::into_inner);
    let mut known = said.get(&folder).cloned().unwrap_or_default();
    drop(said);
    known.extend(on_the_disk().remove(&folder).unwrap_or_default());
    let is_new = |command: &FolderCommand| !known.contains(&digest(command));
    commands.into_iter().filter(is_new).collect()
}

pub(super) fn keep(folder: &Path, commands: &[FolderCommand]) -> io::Result<()> {
    let folder = named(folder);
    let mut said = SAID.lock().unwrap_or_else(PoisonError::into_inner);
    let here = said.entry(folder.clone()).or_default();
    here.extend(commands.iter().map(digest));
    let Some(home) = home() else {
        return Ok(());
    };
    let mut kept = on_the_disk();
    kept.entry(folder).or_default().extend(here.iter().cloned());
    write(&home, &kept)
}

pub fn trusted_folders() -> Vec<PathBuf> {
    let said = SAID.lock().unwrap_or_else(PoisonError::into_inner);
    let known: BTreeSet<PathBuf> = said
        .keys()
        .chain(on_the_disk().keys())
        .map(|name| project_of(name))
        .collect();
    known.into_iter().collect()
}

pub fn forget_trust(folder: &Path) -> io::Result<()> {
    let mut said = SAID.lock().unwrap_or_else(PoisonError::into_inner);
    let mut kept = on_the_disk();
    let known = kept.len();
    kept.retain(|name, _| project_of(name) != folder);
    if let Some(home) = home().filter(|_| kept.len() != known) {
        write(&home, &kept)?;
    }
    said.retain(|name, _| project_of(name) != folder);
    Ok(())
}

fn project_of(name: &str) -> PathBuf {
    let folder = Path::new(name);
    let project = folder.parent().filter(|_| folder.ends_with(OF_A_PROJECT));
    project.unwrap_or(folder).to_path_buf()
}

fn home() -> Option<PathBuf> {
    let home = HOME.read().unwrap_or_else(PoisonError::into_inner);
    home.clone()
}

fn on_the_disk() -> Folders {
    let read = home().and_then(|home| fs::read(home.join(FILE)).ok());
    let read = read.and_then(|text| serde_json::from_slice(&text).ok());
    read.unwrap_or_default()
}

fn write(home: &Path, kept: &Folders) -> io::Result<()> {
    let text = serde_json::to_vec_pretty(kept)?;
    disk::create_own_folder(home)?;
    let half = home.join(HALF);
    disk::create_own_file(&half)?;
    let mut file = fs::OpenOptions::new()
        .write(true)
        .truncate(true)
        .open(&half)?;
    file.write_all(&text)?;
    file.sync_all()?;
    fs::rename(half, home.join(FILE))
}

fn named(folder: &Path) -> String {
    let real = folder.canonicalize();
    let folder = real.as_deref().unwrap_or(folder);
    folder.to_string_lossy().into_owned()
}

fn digest(command: &FolderCommand) -> String {
    let mut hash = Sha256::new();
    for part in [&command.module, &command.name, &command.runs] {
        hash.update(part.len().to_le_bytes());
        hash.update(part);
    }
    let mut told = String::new();
    for byte in hash.finalize() {
        let _ = write!(told, "{byte:02x}");
    }
    told
}
