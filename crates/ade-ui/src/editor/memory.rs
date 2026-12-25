use std::collections::BTreeSet;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use super::desk::Tab;
use super::page::Areas;
use super::tongue::Consent;

const FILE: &str = "desk.json";
const DRAFT: &str = "desk.json.new";

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Memory {
    #[serde(default)]
    pub tabs: Vec<Tab>,
    #[serde(default)]
    pub front: usize,
    #[serde(default)]
    pub recent: Vec<PathBuf>,
    #[serde(default)]
    pub servers: Consent,
    #[serde(default)]
    pub formed: BTreeSet<String>,
    #[serde(default)]
    pub opens_in: Option<String>,
    #[serde(default)]
    pub areas: Option<Areas>,
    #[serde(default)]
    pub is_over: bool,
}

impl Memory {
    pub fn read(home: &Path) -> Option<Self> {
        let bytes = fs::read(home.join(FILE)).ok()?;
        serde_json::from_slice(&bytes).ok()
    }

    pub fn write(&self, home: &Path) -> io::Result<()> {
        let draft = home.join(DRAFT);
        fs::create_dir_all(home)?;
        fs::write(&draft, serde_json::to_vec(self)?)?;
        fs::rename(draft, home.join(FILE))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_was_open_is_read_back_and_a_broken_file_is_nothing() {
        let home = tempfile::tempdir().unwrap();
        assert_eq!(Memory::read(home.path()), None);
        let memory = Memory {
            tabs: vec![Tab {
                path: "/work/shop/корзина.dart".into(),
                is_preview: true,
            }],
            front: 0,
            recent: vec!["/work/shop/total.dart".into()],
            servers: Consent::default(),
            formed: BTreeSet::from(["Dart".into()]),
            opens_in: Some("Zed".into()),
            areas: None,
            is_over: true,
        };
        memory.write(home.path()).unwrap();
        assert_eq!(Memory::read(home.path()), Some(memory));
        fs::write(home.path().join(FILE), "{").unwrap();
        assert_eq!(Memory::read(home.path()), None);
    }
}
