use std::path::{Path, PathBuf};

const COMPOSE_FILES: [&str; 4] = [
    "compose.yaml",
    "compose.yml",
    "docker-compose.yml",
    "docker-compose.yaml",
];

pub fn compose_file(root: &Path) -> Option<PathBuf> {
    let files = COMPOSE_FILES.iter().map(|name| root.join(name));
    files.into_iter().find(|file| file.is_file())
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Place {
    root: PathBuf,
    copies: Vec<PathBuf>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Whose<'a> {
    Ours,
    OfACopy(&'a Path),
}

impl Place {
    pub fn new(root: &Path, copies: impl IntoIterator<Item = PathBuf>) -> Self {
        Self {
            root: root.to_owned(),
            copies: copies.into_iter().collect(),
        }
    }

    pub(crate) fn as_the_disk_names_it(&self) -> Self {
        Self {
            root: whole(&self.root),
            copies: self.copies.iter().map(|copy| whole(copy)).collect(),
        }
    }

    pub fn root(&self) -> &Path {
        &self.root
    }

    pub(crate) fn whose(&self, dir: &Path) -> Option<Whose<'_>> {
        let dir = whole(dir);
        if dir == self.root {
            return Some(Whose::Ours);
        }
        let copy = self.copies.iter().find(|copy| **copy == dir)?;
        Some(Whose::OfACopy(copy))
    }
}

pub(crate) fn is_named_after(project: &str, folder: &Path) -> bool {
    let name = folder.file_name().unwrap_or_default().to_string_lossy();
    let name: String = name
        .to_lowercase()
        .chars()
        .filter(|letter| letter.is_ascii_alphanumeric() || matches!(letter, '-' | '_'))
        .collect();
    name.trim_start_matches(['-', '_']) == project
}

fn whole(path: &Path) -> PathBuf {
    path.canonicalize().unwrap_or_else(|_| path.to_owned())
}
