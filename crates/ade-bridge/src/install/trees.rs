use std::fs;
use std::path::{Path, PathBuf};

const LINKED: &str = "worktrees";
const POINTS_TO: &str = "gitdir:";

#[derive(Clone, Debug)]
pub(super) struct Trees {
    pub home: PathBuf,
    pub within: PathBuf,
    pub exclude: PathBuf,
    pub is_at_home: bool,
    pub main: Option<PathBuf>,
    pub copies: Vec<PathBuf>,
    pub strangers: Vec<PathBuf>,
}

impl Trees {
    pub fn of(root: &Path) -> Option<Self> {
        let own = root.join(".git");
        let is_at_home = own.is_dir();
        let git = match is_at_home {
            true => own.clone(),
            false => shared_by(&own)?,
        };
        let is_plain = git.file_name().is_some_and(|name| name == ".git");
        let main = git.parent().filter(|_| is_plain && !is_at_home);
        let main = main.filter(|main| main.join(".git").is_dir());
        let home = match (is_at_home, main) {
            (true, _) => root.to_path_buf(),
            (false, Some(main)) => main.to_path_buf(),
            (false, None) => git.clone(),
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
            main: main.map(Path::to_path_buf),
            copies: Vec::new(),
            strangers: Vec::new(),
        };
        found.looks_for_copies(root, &git);
        Some(found)
    }

    pub fn beside(&self) -> impl Iterator<Item = &PathBuf> {
        self.main.iter().chain(&self.copies)
    }

    fn looks_for_copies(&mut self, root: &Path, git: &Path) {
        let Ok(noted) = fs::read_dir(git.join(LINKED)) else {
            return;
        };
        for note in noted.flatten().map(|note| note.path()) {
            let Some(folder) = named_in(&note).and_then(|its_git| folder_of(&its_git)) else {
                continue;
            };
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
        self.copies.sort();
        self.strangers.sort();
    }
}

pub(super) fn door_of(root: &Path) -> PathBuf {
    let own = root.join(".git");
    let shared = match own.is_dir() {
        true => Some(own),
        false => shared_by(&own),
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
    (is_linked && same(&back, own)).then(|| linked.parent().map(Path::to_path_buf))?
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
