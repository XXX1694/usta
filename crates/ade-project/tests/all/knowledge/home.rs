use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use ade_project::knowledge::{
    Clash, Ground, Knowledge, Places, SaidByUsta, Sort, Source, clashes, knowledge,
};
use serde_json::Value;
use tempfile::TempDir;

pub const HOOK_MARK: &str = "usta-forward";
pub const TOLD: &str = "You lead the other agents of this window.";

pub struct Home {
    _kept: TempDir,
    pub places: Places,
    pub tree: Vec<String>,
}

impl Home {
    pub fn new() -> Self {
        Self::with_the_session_in("harbor")
    }

    pub fn with_the_session_in(folder: &str) -> Self {
        let kept = tempfile::tempdir().unwrap();
        let top = kept.path().canonicalize().unwrap();
        fs::create_dir_all(top.join("maria/.claude")).unwrap();
        fs::create_dir_all(top.join("maria/harbor/.git")).unwrap();
        fs::create_dir_all(top.join("maria").join(folder)).unwrap();
        let home = top.join("maria");
        let places = Places {
            organization: top.join("organization"),
            ..Places::around(&home.join(folder), &home, None)
        };
        Self {
            _kept: kept,
            places,
            tree: Vec::new(),
        }
    }

    pub fn seen_from(self, folder: &Path) -> Self {
        let places = Places {
            organization: self.places.organization.clone(),
            ..Places::around(folder, &self.places.home, None)
        };
        Self { places, ..self }
    }

    pub fn write(&self, file: impl AsRef<Path>, text: &str) -> PathBuf {
        let file = self.places.home.join(file);
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        fs::write(&file, text).unwrap();
        file
    }

    pub fn write_json(&self, file: impl AsRef<Path>, said: Value) -> PathBuf {
        self.write(file, &said.to_string())
    }

    pub fn knows(&self) -> Knowledge {
        self.knows_with(&[])
    }

    pub fn knows_with(&self, servers: &[&str]) -> Knowledge {
        let usta = SaidByUsta {
            texts: &[("orchestrator", TOLD)],
            hook_mark: HOOK_MARK,
            servers,
        };
        knowledge(&self.places, &self.tree, &usta)
    }
}

impl Home {
    pub fn clashes(&self, ignored: &[&str]) -> Vec<Clash> {
        self.clashes_in(ignored).0
    }

    pub fn clashes_in(&self, ignored: &[&str]) -> (Vec<Clash>, Duration) {
        let ignored = |asked: &[String]| -> HashSet<String> {
            asked
                .iter()
                .filter(|path| ignored.contains(&path.as_str()))
                .cloned()
                .collect()
        };
        let ground = Ground {
            places: &self.places,
            tree: &self.tree,
            ignored: &ignored,
        };
        let known = self.knows();
        let begun = Instant::now();
        let found = clashes(&known, &ground);
        (found, begun.elapsed())
    }

    pub fn has(&mut self, files: &[&str]) {
        self.tree = files.iter().map(|file| (*file).to_owned()).collect();
    }
}

pub fn named<'a>(known: &'a Knowledge, name: &str) -> &'a Source {
    let mut found = known.sources.iter().filter(|source| source.name == name);
    let first = found.next().unwrap_or_else(|| panic!("{name} is not told"));
    assert!(found.next().is_none(), "{name} is told twice");
    first
}

pub fn names(known: &Knowledge, sort: Sort) -> Vec<&str> {
    known.of(sort).map(|source| source.name.as_str()).collect()
}
