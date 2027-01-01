use std::fs;
use std::path::{Path, PathBuf};

use ade_git::EarlierStates;

use super::plans::is_a_link;

const LINKED: &str = "worktrees";
const INSIDE_ANOTHER: &str = "worktree";
const WITHOUT_FILES: &str = "bare";
pub(super) const EARLIER_STATES: &str = "usta";
const MOST_LOOKED_AT: usize = 1_000;
const POINTS_TO: &str = "gitdir:";
const MEANS_YES: [&str; 4] = ["true", "yes", "on", "1"];

#[derive(Clone, Debug)]
pub(super) struct Trees {
    pub home: PathBuf,
    pub within: PathBuf,
    pub exclude: PathBuf,
    pub is_at_home: bool,
    pub leads: bool,
    pub main: Option<PathBuf>,
    pub copies: Vec<PathBuf>,
    pub strangers: Vec<PathBuf>,
}

impl Trees {
    pub fn of(root: &Path) -> Option<Self> {
        let own = root.join(".git");
        let is_at_home = own.is_dir();
        let apart = git_apart(root);
        let leads = is_at_home || apart.is_some();
        let git = match (is_at_home, apart) {
            (true, _) => own.clone(),
            (false, Some(apart)) => apart,
            (false, None) => shared_by(&own)?,
        };
        let is_plain = git.file_name().is_some_and(|name| name == ".git");
        let main = match (leads, is_plain) {
            (true, _) => None,
            (false, true) => git.parent().map(Path::to_path_buf),
            (false, false) => files_of(&git),
        };
        let main = main.filter(|main| main.join(".git").exists());
        let home = match (is_at_home, &main) {
            (true, _) => root.to_path_buf(),
            (false, Some(main)) if is_plain => main.clone(),
            (false, _) => git.clone(),
        };
        let within = match is_at_home {
            true => root.to_path_buf(),
            false => git.clone(),
        };
        let exclude = match is_at_home {
            true => own.join("info").join("exclude"),
            false => git.join("info").join("exclude"),
        };
        let mut found = Self {
            home,
            within,
            exclude,
            is_at_home,
            leads,
            main,
            copies: Vec::new(),
            strangers: Vec::new(),
        };
        found.looks_for_copies(root, &git);
        Some(found)
    }

    pub fn noted_apart_from(&self, root: &Path) -> Option<PathBuf> {
        (!self.is_at_home && self.home != root).then(|| self.home.clone())
    }

    pub fn beside(&self) -> impl Iterator<Item = &PathBuf> {
        self.main.iter().chain(&self.copies)
    }

    fn looks_for_copies(&mut self, root: &Path, git: &Path) {
        let Ok(noted) = fs::read_dir(git.join(LINKED)) else {
            return;
        };
        let mut moved = Vec::new();
        for note in noted.flatten().map(|note| note.path()) {
            let Some(folder) = named_in(&note).and_then(|its_git| folder_of(&its_git)) else {
                continue;
            };
            if is_gone(&folder) {
                moved.push((note, folder));
                continue;
            }
            let is_known = |known: &Path| same(known, &folder);
            if is_known(root) || self.main.as_deref().is_some_and(is_known) {
                continue;
            }
            let back = pointed_to_by(&folder.join(".git"));
            match back.is_some_and(|back| same(&back, &note)) {
                true => self.copies.push(folder),
                false if folder.exists() => self.strangers.push(folder),
                false => {}
            }
        }
        let found = found_again(root, &moved);
        let main = self.main.as_deref();
        let is_new =
            |folder: &PathBuf| !same(folder, root) && !main.is_some_and(|main| same(main, folder));
        self.copies.extend(found.into_iter().filter(is_new));
        self.copies.sort();
        self.strangers.sort();
    }
}

pub(super) fn door_of(root: &Path) -> PathBuf {
    let own = root.join(".git");
    let shared = match own.is_dir() {
        true => Some(own),
        false => git_apart(root).or_else(|| shared_by(&own)),
    };
    shared.unwrap_or_else(|| root.to_path_buf())
}

pub(super) fn is_one_of(folder: &Path, known: &[PathBuf]) -> bool {
    known.iter().any(|known| same(known, folder))
}

fn shared_by(own: &Path) -> Option<PathBuf> {
    let note = pointed_to_by(own)?;
    let back = named_in(&note)?;
    let linked = note.parent()?;
    let is_linked = linked.file_name().is_some_and(|name| name == LINKED);
    let is_its_own = same(&back, own) || is_gone(&back);
    (is_linked && is_its_own).then(|| linked.parent().map(Path::to_path_buf))?
}

pub(super) fn may_have_copies_nobody_finds(root: &Path) -> bool {
    root.join(".git").is_file()
}

#[derive(Debug, PartialEq, Eq)]
pub(super) enum States {
    None,
    Go(PathBuf),
    Stay,
    HoldMore { own: PathBuf, stranger: PathBuf },
}

pub(super) fn earlier_states(root: &Path) -> States {
    let own = root.join(".git");
    let Some(git) = proven_git_of(root, &own) else {
        let named = match own.is_dir() {
            true => Some(own),
            false => pointed_to_by(&own),
        };
        let kept = named.filter(|git| !has_no_files_of_its_own(git) && holds_states(git));
        return kept.map_or(States::None, |_| States::Stay);
    };
    match ade_git::earlier_states(&git) {
        EarlierStates::None => States::None,
        EarlierStates::CanGo => States::Go(git),
        EarlierStates::Stay => States::Stay,
        EarlierStates::HoldsMore(stranger) => States::HoldMore {
            own: git.join(EARLIER_STATES),
            stranger,
        },
    }
}

fn proven_git_of(root: &Path, own: &Path) -> Option<PathBuf> {
    let git = match (is_a_link(own), own.is_dir()) {
        (true, _) => behind_a_link(root, own),
        (false, true) => Some(own.to_path_buf()),
        (false, false) => git_apart(root).or_else(|| note_of(own)),
    };
    git.filter(|git| is_a_git_folder(git) && !has_no_files_of_its_own(git))
}

fn is_a_git_folder(git: &Path) -> bool {
    let holds_the_rest = git.join("objects").is_dir() || git.join("commondir").is_file();
    git.join("HEAD").is_file() && holds_the_rest
}

fn has_no_files_of_its_own(git: &Path) -> bool {
    let said = set_in(git, WITHOUT_FILES);
    said.is_some_and(|bare| MEANS_YES.iter().any(|yes| bare.eq_ignore_ascii_case(yes)))
}

fn behind_a_link(root: &Path, own: &Path) -> Option<PathBuf> {
    let git = own.canonicalize().ok()?;
    let files = git.join(set_in(&git, INSIDE_ANOTHER)?);
    same(&files, root).then_some(git)
}

fn note_of(own: &Path) -> Option<PathBuf> {
    let note = pointed_to_by(own)?;
    let back = named_in(&note)?;
    same(&back, own).then_some(note)
}

fn holds_states(git: &Path) -> bool {
    let own = git.join(EARLIER_STATES);
    if !fs::symlink_metadata(&own).is_ok_and(|found| found.is_dir()) {
        return false;
    }
    let kept = fs::read_dir(own).ok();
    kept.is_some_and(|kept| kept.flatten().any(|entry| entry.path().is_dir()))
}

fn git_apart(root: &Path) -> Option<PathBuf> {
    let own = root.join(".git");
    if !own.exists() {
        return holds_no_files(root).then(|| root.to_path_buf());
    }
    let git = pointed_to_by(&own).filter(|_| own.is_file())?;
    let is_of_the_root = files_of(&git).is_some_and(|files| same(&files, root));
    let is_beside = git.parent().is_some_and(|folder| same(folder, root)) && holds_no_files(&git);
    (is_of_the_root || is_beside).then_some(git)
}

fn holds_no_files(git: &Path) -> bool {
    let is_one = git.join("HEAD").is_file() && git.join("objects").is_dir();
    is_one && has_no_files_of_its_own(git)
}

fn files_of(git: &Path) -> Option<PathBuf> {
    let files = git.join(set_in(git, INSIDE_ANOTHER)?);
    let back = pointed_to_by(&files.join(".git"))?;
    same(&back, git).then(|| files.canonicalize().ok())?
}

fn set_in(git: &Path, wanted: &str) -> Option<String> {
    let text = fs::read_to_string(git.join("config")).ok()?;
    let mut is_core = false;
    let mut found = None;
    for line in text.lines().map(str::trim) {
        if line.starts_with('[') {
            is_core = line.eq_ignore_ascii_case("[core]");
        }
        let Some((name, value)) = line.split_once('=').filter(|_| is_core) else {
            continue;
        };
        if name.trim().eq_ignore_ascii_case(wanted) {
            found = Some(value.trim().trim_matches('"').to_owned());
        }
    }
    found
}

fn is_gone(place: &Path) -> bool {
    place.try_exists().is_ok_and(|is_there| !is_there)
}

fn found_again(root: &Path, moved: &[(PathBuf, PathBuf)]) -> Vec<PathBuf> {
    if moved.is_empty() {
        return Vec::new();
    }
    let home = std::env::home_dir();
    let stands_above_home = |place: &Path| home.as_deref().is_some_and(|it| it.starts_with(place));
    let old = moved.iter().filter_map(|(_, folder)| folder.parent());
    let mut places: Vec<&Path> = old.chain(root.parent()).collect();
    places.sort_unstable();
    places.dedup();
    places.retain(|place| !stands_above_home(place));
    let beside = places
        .into_iter()
        .filter_map(|place| fs::read_dir(place).ok())
        .flat_map(|entries| entries.flatten().take(MOST_LOOKED_AT))
        .filter(|entry| entry.file_type().is_ok_and(|kind| kind.is_dir()))
        .map(|entry| entry.path());
    let is_noted = |folder: &PathBuf| {
        let own = folder.join(".git");
        let note = pointed_to_by(&own).filter(|_| own.is_file());
        note.is_some_and(|note| moved.iter().any(|(known, _)| same(known, &note)))
    };
    beside.filter(is_noted).collect()
}

fn pointed_to_by(file: &Path) -> Option<PathBuf> {
    let text = fs::read_to_string(file).ok()?;
    let named = text.trim().strip_prefix(POINTS_TO)?.trim();
    Some(from(file.parent()?, named))
}

fn named_in(note: &Path) -> Option<PathBuf> {
    let text = fs::read_to_string(note.join("gitdir")).ok()?;
    Some(from(note, text.trim()))
}

fn folder_of(its_git: &Path) -> Option<PathBuf> {
    its_git.parent().map(Path::to_path_buf)
}

fn from(folder: &Path, named: &str) -> PathBuf {
    let named = Path::new(named);
    if named.is_absolute() {
        return named.to_path_buf();
    }
    let joined = folder.join(named);
    let parent = joined
        .parent()
        .and_then(|parent| parent.canonicalize().ok());
    match (parent, joined.file_name()) {
        (Some(parent), Some(name)) => parent.join(name),
        _ => joined,
    }
}

fn same(one: &Path, other: &Path) -> bool {
    match (one.canonicalize(), other.canonicalize()) {
        (Ok(one), Ok(other)) => one == other,
        _ => false,
    }
}
