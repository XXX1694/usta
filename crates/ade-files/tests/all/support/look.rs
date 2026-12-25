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

    pub fn is_the_same_as(&self, before: &Self) {
        let told = |look: &Self| -> Vec<String> {
            let Self {
                mode,
                owner,
                flags,
                born,
                links,
                ..
            } = look;
            let first = format!("{mode:o} {owner:?} {flags} {born:?} {links}");
            [vec![first], look.notes.clone(), look.rules.clone()].concat()
        };
        let (now, then) = (told(self), told(before));
        let differs = now.iter().zip(&then).filter(|(now, then)| now != then);
        let short = |told: &String| told.chars().take(200).collect::<String>();
        let first = differs.map(|(now, then)| [short(now), short(then)]);
        let first: Vec<_> = first.take(3).collect();
        assert!(first.is_empty() && now.len() == then.len(), "{first:#?}");
    }
}

fn notes(path: &Path) -> Vec<String> {
    let told = run("/usr/bin/xattr", &["-l", "-x"], path);
    let mut notes: Vec<String> = Vec::new();
    for line in told.lines() {
        match notes.last_mut() {
            Some(note) if !line.ends_with(':') => note.push_str(line),
            _ => notes.push(line.to_owned()),
        }
    }
    notes.sort();
    notes
}

fn rules(path: &Path) -> Vec<String> {
    run("/bin/ls", &["-lde"], path)
        .lines()
        .skip(1)
        .map(str::to_owned)
        .collect()
}
