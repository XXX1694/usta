use std::collections::HashMap;
use std::ffi::OsString;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use serde::Deserialize;

const FILE: &str = ".claude.json";
const FOLDER: &str = "CLAUDE_CONFIG_DIR";
const HOME: &str = "HOME";
const GIT: &str = ".git";
const ELSEWHERE: &str = "gitdir:";
const WORKTREES: &str = "worktrees";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Greeting {
    FirstSetup,
    Trust,
}

#[derive(Debug, Default, Deserialize)]
struct Known {
    #[serde(rename = "hasCompletedOnboarding", default)]
    is_set_up: bool,
    #[serde(default)]
    projects: HashMap<String, Folder>,
}

#[derive(Debug, Default, Deserialize)]
struct Folder {
    #[serde(rename = "hasTrustDialogAccepted", default)]
    is_trusted: bool,
}

pub fn config_file() -> Option<PathBuf> {
    config_file_of(std::env::var_os(FOLDER), std::env::var_os(HOME))
}

fn config_file_of(folder: Option<OsString>, home: Option<OsString>) -> Option<PathBuf> {
    folder
        .filter(|folder| !folder.is_empty())
        .or(home)
        .map(|folder| config_in(Path::new(&folder)))
}

pub(crate) fn config_in(folder: &Path) -> PathBuf {
    folder.join(FILE)
}

pub fn greeting(config: &Path, root: &Path) -> Option<Greeting> {
    let known: Known = match fs::read(config) {
        Ok(text) => serde_json::from_slice(&text).ok()?,
        Err(error) if error.kind() == io::ErrorKind::NotFound => Known::default(),
        Err(_) => return None,
    };
    if !known.is_set_up {
        return Some(Greeting::FirstSetup);
    }
    let is_trusted = |folder: &Path| {
        known
            .projects
            .get(folder.to_string_lossy().as_ref())
            .is_some_and(|folder| folder.is_trusted)
    };
    let real = fs::canonicalize(root).unwrap_or_else(|_| root.to_path_buf());
    let trusted = match repositories_of(&real) {
        Some(repositories) => repositories.iter().any(|root| is_trusted(root)),
        None => real.ancestors().any(is_trusted),
    };
    (!trusted).then_some(Greeting::Trust)
}

fn repositories_of(folder: &Path) -> Option<Vec<PathBuf>> {
    let root = folder
        .ancestors()
        .find(|folder| folder.join(GIT).exists())?;
    let main = fs::read_to_string(root.join(GIT))
        .ok()
        .and_then(|link| main_repository(root, &link));
    Some(std::iter::once(root.to_path_buf()).chain(main).collect())
}

fn main_repository(worktree: &Path, link: &str) -> Option<PathBuf> {
    let place = worktree.join(link.trim().strip_prefix(ELSEWHERE)?.trim());
    let listed = place.parent()?;
    let git = listed
        .file_name()
        .filter(|name| *name == WORKTREES)
        .and(listed.parent())?;
    let root = git.parent()?;
    Some(fs::canonicalize(root).unwrap_or_else(|_| root.to_path_buf()))
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    struct Mac {
        folder: tempfile::TempDir,
        root: PathBuf,
    }

    impl Mac {
        fn new() -> Self {
            let folder = tempfile::tempdir().unwrap();
            let root = fs::canonicalize(folder.path()).unwrap();
            Self { folder, root }
        }

        fn folder(&self, name: &str) -> PathBuf {
            let folder = self.root.join(name);
            fs::create_dir_all(&folder).unwrap();
            folder
        }

        fn repository(&self, name: &str) -> PathBuf {
            let root = self.folder(name);
            fs::create_dir_all(root.join(GIT)).unwrap();
            root
        }

        fn trusting(&self, trusted: &[&Path]) -> PathBuf {
            let projects: HashMap<String, serde_json::Value> = trusted
                .iter()
                .map(|root| {
                    let accepted = json!({ "hasTrustDialogAccepted": true });
                    (root.to_string_lossy().into_owned(), accepted)
                })
                .collect();
            let known = json!({ "hasCompletedOnboarding": true, "projects": projects });
            let file = self.folder.path().join(FILE);
            fs::write(&file, known.to_string()).unwrap();
            file
        }
    }

    #[test]
    fn a_new_claude_code_asks_for_its_first_settings() {
        let mac = Mac::new();
        let file = mac.root.join(FILE);
        let shop = mac.folder("shop");
        assert_eq!(greeting(&file, &shop), Some(Greeting::FirstSetup));
        fs::write(&file, r#"{ "firstStartVersion": "2.1.357" }"#).unwrap();
        assert_eq!(greeting(&file, &shop), Some(Greeting::FirstSetup));
        fs::write(&file, "{ half a file").unwrap();
        assert_eq!(greeting(&file, &shop), None, "nothing is known");
    }

    #[test]
    fn a_folder_is_asked_about_until_it_or_one_above_it_is_trusted() {
        let mac = Mac::new();
        let shop = mac.folder("мои проекты/shop");
        assert_eq!(greeting(&mac.trusting(&[]), &shop), Some(Greeting::Trust));
        assert_eq!(greeting(&mac.trusting(&[&shop]), &shop), None);
        let above = mac.folder("мои проекты");
        assert_eq!(greeting(&mac.trusting(&[&above]), &shop), None);
    }

    #[test]
    fn a_repository_is_trusted_by_its_own_root_alone() {
        let mac = Mac::new();
        let shop = mac.repository("work/shop");
        let inside = mac.folder("work/shop/src");
        let above = mac.folder("work");
        let around = mac.trusting(&[&above]);
        assert_eq!(greeting(&around, &shop), Some(Greeting::Trust));
        let file = mac.trusting(&[&shop]);
        assert_eq!(greeting(&file, &shop), None);
        assert_eq!(greeting(&file, &inside), None);
    }

    #[test]
    fn a_worktree_is_trusted_with_its_repository() {
        let mac = Mac::new();
        let shop = mac.repository("shop");
        let listed = mac.folder("shop/.git/worktrees/slot-1");
        let slot = mac.folder("pool/slot-1");
        let link = format!("gitdir: {}\n", listed.display());
        fs::write(slot.join(GIT), link).unwrap();
        assert_eq!(greeting(&mac.trusting(&[&shop]), &slot), None);
        assert_eq!(greeting(&mac.trusting(&[]), &slot), Some(Greeting::Trust));
    }

    #[test]
    fn the_file_stands_in_the_folder_claude_code_was_given() {
        let named = |folder: Option<&str>, home: Option<&str>| {
            config_file_of(folder.map(OsString::from), home.map(OsString::from))
        };
        assert_eq!(
            named(Some("/cfg"), Some("/Users/dev")),
            Some(PathBuf::from("/cfg/.claude.json"))
        );
        assert_eq!(
            named(Some(""), Some("/Users/dev")),
            Some(PathBuf::from("/Users/dev/.claude.json"))
        );
        assert_eq!(named(None, None), None);
    }
}
