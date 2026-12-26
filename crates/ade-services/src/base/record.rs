use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use ade_core::Base;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

const ENDING: &str = "base.json";
const LONGEST: usize = 63;
const MARK: &str = "_copy_";

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Own {
    pub(crate) base: Base,
    pub(crate) name: String,
    pub(crate) is_made: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Record {
    pub(crate) root: PathBuf,
    pub(crate) branch: Option<String>,
    pub(crate) bases: Vec<Own>,
}

fn file_of(copy: &Path) -> PathBuf {
    let mut name = copy.as_os_str().to_owned();
    name.push(".");
    name.push(ENDING);
    PathBuf::from(name)
}

impl Record {
    pub(crate) fn of(copy: &Path) -> Option<Self> {
        Self::read(copy).ok().flatten()
    }

    pub(crate) fn read(copy: &Path) -> io::Result<Option<Self>> {
        match fs::read_to_string(file_of(copy)) {
            Ok(text) => Ok(Some(serde_json::from_str(&text)?)),
            Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
            Err(error) => Err(error),
        }
    }

    pub(crate) fn writes(&self, copy: &Path) -> io::Result<()> {
        let text = serde_json::to_vec_pretty(self).map_err(io::Error::other)?;
        let (file, draft) = (file_of(copy), file_of(copy).with_extension("tmp"));
        ade_core::disk::create_own_file(&draft)?;
        fs::write(&draft, text)?;
        fs::rename(&draft, &file)
    }

    pub(crate) fn forgets(copy: &Path) -> io::Result<()> {
        match fs::remove_file(file_of(copy)) {
            Err(error) if error.kind() != io::ErrorKind::NotFound => Err(error),
            _ => Ok(()),
        }
    }

    pub(crate) fn has_made(&self, name: &str) -> bool {
        let mut own = self.bases.iter().filter(|own| own.is_made);
        own.any(|own| own.name == name)
    }

    pub(crate) fn of_the_gone(folder: &Path) -> Vec<(PathBuf, Self)> {
        let entries = fs::read_dir(folder).into_iter().flatten().flatten();
        let copies = entries.filter_map(|entry| {
            let path = entry.path().to_string_lossy().into_owned();
            let copy = path.strip_suffix(ENDING)?.strip_suffix('.')?;
            Some(PathBuf::from(copy))
        });
        let gone = copies.filter(|copy| !copy.exists());
        gone.filter_map(|copy| Self::of(&copy).map(|record| (copy, record)))
            .collect()
    }
}

pub(crate) fn own_name(base: &Base, copy: &Path) -> String {
    let Base::Server { name, .. } = base else {
        return base.name().to_owned();
    };
    named_after(name, copy)
}

pub(crate) fn named_after(name: &str, copy: &Path) -> String {
    let folder = copy.file_name().unwrap_or_default().to_string_lossy();
    let digits = folder.trim_start_matches(|sign: char| !sign.is_ascii_digit());
    let is_a_number = !digits.is_empty() && digits.chars().all(|sign| sign.is_ascii_digit());
    let mark = match is_a_number {
        true => digits.to_owned(),
        false => {
            let print = Sha256::digest(copy.as_os_str().as_encoded_bytes());
            print.iter().take(3).map(|it| format!("{it:02x}")).collect()
        }
    };
    let end = format!("{MARK}{mark}");
    let begin: String = name.chars().take(LONGEST - end.len()).collect();
    begin + &end
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_base_of_a_copy_is_named_after_both() {
        let name = |base: &str, copy: &str| named_after(base, Path::new(copy));
        assert_eq!(name("harbor_dev", "/w/harbor/slot-3"), "harbor_dev_copy_3");
        assert_eq!(name("harbor_dev", "/w/harbor/3"), "harbor_dev_copy_3");
        let long = name(&"a".repeat(80), "/w/slot-12");
        assert_eq!((long.len(), long.ends_with("_copy_12")), (63, true));
        let (one, two) = (name("harbor", "/w/one"), name("harbor", "/w/two"));
        assert_ne!(one, two);
        assert!(one.starts_with("harbor_copy_"), "{one}");
    }

    #[test]
    fn a_record_outlives_its_copy_and_is_found_then() {
        let folder = tempfile::tempdir().unwrap();
        let copy = folder.path().join("slot-1");
        fs::create_dir(&copy).unwrap();
        let record = Record {
            root: folder.path().to_owned(),
            branch: Some("task/one".to_owned()),
            bases: vec![Own {
                base: Base::File {
                    path: "dev.db".to_owned(),
                },
                name: "dev.db".to_owned(),
                is_made: true,
            }],
        };
        record.writes(&copy).unwrap();
        assert_eq!(Record::of(&copy), Some(record.clone()));
        assert!(record.has_made("dev.db") && !record.has_made("other.db"));
        assert!(Record::of_the_gone(folder.path()).is_empty());
        fs::remove_dir(&copy).unwrap();
        assert_eq!(Record::of_the_gone(folder.path()), [(copy.clone(), record)]);
        Record::forgets(&copy).unwrap();
        assert_eq!(Record::of(&copy), None);
    }
}
