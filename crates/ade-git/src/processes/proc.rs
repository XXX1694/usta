use std::fs;
use std::os::unix::fs::MetadataExt as _;
use std::path::{Path, PathBuf};

const ALL: &str = "/proc";
const ENDED: [&str; 2] = ["Z", "X"];

struct Told {
    name: Vec<u8>,
    group: i32,
}

fn told_of(process: i32) -> Option<Told> {
    let told = fs::read(format!("{ALL}/{process}/stat")).ok()?;
    let begins = told.iter().position(|byte| *byte == b'(')?;
    let ends = told.iter().rposition(|byte| *byte == b')')?;
    let name = told.get(begins + 1..ends)?.to_vec();
    let rest = String::from_utf8_lossy(told.get(ends + 1..)?).into_owned();
    let mut rest = rest.split_ascii_whitespace();
    let state = rest.next()?;
    let group = rest.nth(1)?.parse().ok()?;
    (!ENDED.contains(&state)).then_some(Told { name, group })
}

pub(super) fn all() -> Option<Vec<i32>> {
    let entries = fs::read_dir(ALL).ok()?.flatten();
    let names = entries.filter_map(|entry| entry.file_name().into_string().ok());
    Some(names.filter_map(|name| name.parse().ok()).collect())
}

pub(super) fn name_of(process: i32) -> Vec<u8> {
    told_of(process).map(|told| told.name).unwrap_or_default()
}

pub(super) fn folder_of(process: i32) -> Option<PathBuf> {
    fs::read_link(format!("{ALL}/{process}/cwd")).ok()
}

pub(super) fn of_group(leader: i32) -> Vec<i32> {
    let all = all().unwrap_or_default().into_iter();
    all.filter(|process| told_of(*process).is_some_and(|told| told.group == leader))
        .collect()
}

pub(super) fn have_open(file: &Path) -> bool {
    let (Ok(sought), Some(all)) = (fs::metadata(file), all()) else {
        return true;
    };
    let is_it = |open: fs::Metadata| (open.dev(), open.ino()) == (sought.dev(), sought.ino());
    all.into_iter().any(|process| {
        let open = fs::read_dir(format!("{ALL}/{process}/fd"));
        let open = open.into_iter().flatten().flatten();
        open.filter_map(|one| fs::metadata(one.path()).ok())
            .any(is_it)
    })
}
