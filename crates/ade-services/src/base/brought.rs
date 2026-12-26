use std::collections::BTreeMap;
use std::fs::{self, File, Metadata};
use std::io::{self, Read as _};
use std::os::unix::fs::MetadataExt as _;
use std::path::Path;

use serde::Deserialize;
use sha2::{Digest as _, Sha256};

const RECORD: &str = "brought.json";
const AT_ONCE: usize = 64 * 1024;

#[derive(Debug, PartialEq, Eq, PartialOrd, Ord, Deserialize)]
struct Moment {
    seconds: i64,
    nanos: i64,
}

#[derive(Debug, Deserialize)]
struct Folder {
    path: String,
    from: Moment,
    until: Moment,
}

#[derive(Debug, Deserialize)]
struct Print {
    sha256: String,
}

#[derive(Debug, Default, Deserialize)]
pub(super) struct Brought {
    #[serde(default)]
    folders: Vec<Folder>,
    #[serde(default)]
    files: BTreeMap<String, Print>,
}

fn print_of(file: &Path) -> io::Result<String> {
    let mut file = File::open(file)?;
    let (mut hasher, mut some) = (Sha256::new(), vec![0; AT_ONCE]);
    loop {
        match file.read(&mut some)? {
            0 => break,
            read => hasher.update(&some[..read]),
        }
    }
    let print = hasher.finalize();
    Ok(print.iter().map(|byte| format!("{byte:02x}")).collect())
}

impl Brought {
    pub(super) fn to(copy: &Path) -> Self {
        let text = fs::read(copy.with_extension(RECORD)).ok();
        let read = text.and_then(|text| serde_json::from_slice(&text).ok());
        read.unwrap_or_default()
    }

    pub(super) fn holds_as_it_came(&self, inside: &str, place: &Path, meta: &Metadata) -> bool {
        let touched = Moment {
            seconds: meta.ctime(),
            nanos: meta.ctime_nsec(),
        };
        let mut folders = self.folders.iter();
        let is_of_a_folder = folders.any(|folder| {
            let is_inside = Path::new(inside).starts_with(&folder.path);
            is_inside && (&folder.from..=&folder.until).contains(&&touched)
        });
        let known = self.files.get(inside).filter(|_| meta.is_file());
        let is_as_it_was = |known: &Print| print_of(place).is_ok_and(|print| print == known.sha256);
        is_of_a_folder || known.is_some_and(is_as_it_was)
    }
}
