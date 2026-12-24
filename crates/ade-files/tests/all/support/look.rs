use std::fs;
use std::os::macos::fs::MetadataExt as _;
use std::path::Path;
use std::time::SystemTime;

use super::run;

#[derive(Debug, PartialEq)]
pub struct Look {
    mode: u32,
    owner: (u32, u32),
    flags: u32,
    born: SystemTime,
    links: u64,
    notes: Vec<String>,
    rules: Vec<String>,
}

impl Look {
    pub fn at(path: &Path) -> Self {
        let known = fs::metadata(path).unwrap();
        Self {
            mode: known.st_mode(),
            owner: (known.st_uid(), known.st_gid()),
            flags: known.st_flags(),
            born: known.created().unwrap(),
            links: known.st_nlink(),
            notes: notes(path),
            rules: rules(path),
        }
    }
}

fn notes(path: &Path) -> Vec<String> {
    run("/usr/bin/xattr", &["-l", "-x"], path)
        .lines()
        .map(str::to_owned)
        .collect()
}

fn rules(path: &Path) -> Vec<String> {
    run("/bin/ls", &["-lde"], path)
        .lines()
        .skip(1)
        .map(str::to_owned)
        .collect()
}
