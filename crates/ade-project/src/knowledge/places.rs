use std::fs;
use std::path::{Path, PathBuf};

const GIT: &str = ".git";
const ELSEWHERE: &str = "gitdir:";
const WORKTREES: &str = "worktrees";
const CONFIG: &str = ".claude";
const STATE: &str = ".claude.json";
const LONGEST_NAME: usize = 200;

#[cfg(target_os = "macos")]
const ORGANIZATION: &str = "/Library/Application Support/ClaudeCode";
#[cfg(not(target_os = "macos"))]
const ORGANIZATION: &str = "/etc/claude-code";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Places {
    pub home: PathBuf,
    pub config: PathBuf,
    pub state: PathBuf,
    pub organization: PathBuf,
    pub folder: PathBuf,
    pub root: PathBuf,
    pub main: PathBuf,
    pub named: Option<String>,
}

impl Places {
    pub fn around(folder: &Path, home: &Path, config: Option<&Path>) -> Self {
        let folder = real(folder);
        let home = real(home);
        let root = folder
            .ancestors()
            .find(|folder| folder.join(GIT).exists())
            .unwrap_or(&folder)
            .to_path_buf();
        let main = main_of(&root).unwrap_or_else(|| root.clone());
        let (config, state) = match config {
            Some(config) => (real(config), real(config).join(STATE)),
            None => (home.join(CONFIG), home.join(STATE)),
        };
        Self {
            home,
            config,
            state,
            organization: PathBuf::from(ORGANIZATION),
            folder,
            root,
            main,
            named: None,
        }
    }

    pub fn name_of(&self, file: &Path) -> String {
        if let Ok(inside) = file.strip_prefix(&self.root) {
            return inside.to_string_lossy().into_owned();
        }
        match file.strip_prefix(&self.home) {
            Ok(inside) => format!("~/{}", inside.to_string_lossy()),
            Err(_) => file.to_string_lossy().into_owned(),
        }
    }

    pub(super) fn all_the_way_down(&self) -> Vec<PathBuf> {
        let mut folders: Vec<PathBuf> = self
            .folder
            .ancestors()
            .filter(|folder| folder.parent().is_some())
            .map(Path::to_path_buf)
            .collect();
        folders.reverse();
        folders
    }

    pub(super) fn is_a_second_copy(&self, folder: &Path) -> bool {
        self.main != self.root
            && self.root.starts_with(&self.main)
            && folder.starts_with(&self.main)
            && !folder.starts_with(&self.root)
    }

    pub(super) fn up_to_the_root(&self) -> Vec<PathBuf> {
        self.folder
            .ancestors()
            .take_while(|folder| folder.starts_with(&self.root))
            .map(Path::to_path_buf)
            .collect()
    }

    pub(super) fn records(&self) -> PathBuf {
        let projects = self.config.join("projects");
        if let Some(name) = &self.named {
            return projects.join(name);
        }
        let name: String = self
            .main
            .to_string_lossy()
            .chars()
            .map(|letter| match letter.is_ascii_alphanumeric() {
                true => letter,
                false => '-',
            })
            .collect();
        if name.len() <= LONGEST_NAME {
            return projects.join(name);
        }
        let begun = &name[..LONGEST_NAME];
        cut_short(&projects, begun).unwrap_or_else(|| projects.join(begun))
    }
}

fn cut_short(projects: &Path, begun: &str) -> Option<PathBuf> {
    let entries = fs::read_dir(projects).ok()?;
    let mut found: Vec<PathBuf> = entries
        .flatten()
        .filter(|entry| entry.file_name().to_string_lossy().starts_with(begun))
        .map(|entry| entry.path())
        .collect();
    found.sort_unstable();
    found.into_iter().next()
}

pub(super) fn real(path: &Path) -> PathBuf {
    path.canonicalize().unwrap_or_else(|_| path.to_path_buf())
}

fn main_of(root: &Path) -> Option<PathBuf> {
    let link = fs::read_to_string(root.join(GIT)).ok()?;
    let kept = root.join(link.trim().strip_prefix(ELSEWHERE)?.trim());
    let shared = kept
        .ancestors()
        .find(|folder| folder.file_name().is_some_and(|name| name == WORKTREES))?
        .parent()?;
    Some(real(shared.parent()?))
}
