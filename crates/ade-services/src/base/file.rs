use std::fs::{self, File};
use std::io::{self, Read as _};
use std::path::{Path, PathBuf};
use std::time::Duration;

use rusqlite::backup::{Backup, StepResult};
use rusqlite::{Connection, OpenFlags};

use super::brought::Brought;

const BEGINS_WITH: &[u8] = b"SQLite format 3\0";
const ENDINGS: [&str; 4] = ["db", "db3", "sqlite", "sqlite3"];
const DEEPEST: usize = 3;
const MOST: usize = 6;
const LARGEST: u64 = 1024 * 1024 * 1024;
const WHOLE: i32 = -1;
const TRIES: u32 = 60;
const PAUSE: Duration = Duration::from_millis(50);
const BESIDE: [&str; 3] = ["-wal", "-shm", "-journal"];
const WHERE_ROWS_ARE: [&str; 3] = ["", "-wal", "-journal"];
const HALF_WRITTEN: &str = ".usta-part";
const NOT_OF_THE_PROJECT: [&str; 12] = [
    "node_modules",
    "target",
    "build",
    "dist",
    "vendor",
    "venv",
    "Pods",
    "DerivedData",
    "coverage",
    "__pycache__",
    "cache",
    "tmp",
];

#[derive(Debug, thiserror::Error)]
pub enum NotCopied {
    #[error("{0}")]
    Files(#[from] io::Error),
    #[error("{0}")]
    Base(#[from] rusqlite::Error),
    #[error("somebody writes to it all the time")]
    Busy,
}

fn is_a_base(file: &Path) -> bool {
    let is_named_so = file.extension().is_some_and(|end| {
        let end = end.to_string_lossy().to_ascii_lowercase();
        ENDINGS.contains(&end.as_str())
    });
    let mut head = [0; BEGINS_WITH.len()];
    let mut is_read = || File::open(file)?.read_exact(&mut head);
    is_named_so && is_read().is_ok() && head == BEGINS_WITH
}

fn seeks(root: &Path, folder: &Path, depth: usize, found: &mut Vec<String>) {
    let Ok(entries) = fs::read_dir(folder) else {
        return;
    };
    let mut entries: Vec<_> = entries.flatten().collect();
    entries.sort_by_key(fs::DirEntry::file_name);
    for entry in entries {
        let (name, path) = (entry.file_name(), entry.path());
        let name = name.to_string_lossy();
        let Ok(kind) = entry.file_type() else {
            continue;
        };
        let is_skipped = name.starts_with('.') || NOT_OF_THE_PROJECT.contains(&&*name);
        if kind.is_dir() && !is_skipped && depth < DEEPEST {
            seeks(root, &path, depth + 1, found);
        } else if kind.is_file()
            && entry.metadata().is_ok_and(|it| it.len() <= LARGEST)
            && is_a_base(&path)
            && let Ok(inside) = path.strip_prefix(root)
        {
            found.push(inside.to_string_lossy().into_owned());
        }
        if found.len() >= MOST {
            return;
        }
    }
}

pub(crate) fn files_in(root: &Path) -> Vec<String> {
    let mut found = Vec::new();
    seeks(root, root, 0, &mut found);
    found
}

fn beside(file: &Path, end: &str) -> PathBuf {
    let mut name = file.as_os_str().to_owned();
    name.push(end);
    PathBuf::from(name)
}

pub(crate) fn is_somebody_elses(copy: &Path, path: &str) -> bool {
    let file = copy.join(path);
    if is_missing(&file) || is_a_link(&file) {
        return false;
    }
    let brought = Brought::to(copy);
    WHERE_ROWS_ARE.iter().any(|end| {
        let inside = format!("{path}{end}");
        let place = copy.join(&inside);
        match fs::symlink_metadata(&place) {
            Ok(meta) => meta.len() > 0 && !brought.holds_as_it_came(&inside, &place, &meta),
            Err(_) => !is_missing(&place),
        }
    })
}

pub(crate) fn stands_by_itself(file: &Path) -> bool {
    file.exists() && !is_a_link(file)
}

fn is_a_link(place: &Path) -> bool {
    fs::symlink_metadata(place).is_ok_and(|meta| meta.is_symlink())
}

fn is_missing(place: &Path) -> bool {
    let found = fs::symlink_metadata(place);
    found.is_err_and(|error| error.kind() == io::ErrorKind::NotFound)
}

fn gone(file: &Path) -> io::Result<()> {
    match fs::remove_file(file) {
        Err(error) if error.kind() != io::ErrorKind::NotFound => Err(error),
        _ => Ok(()),
    }
}

fn steps(from: &Path, to: &Path) -> Result<(), NotCopied> {
    let source = Connection::open_with_flags(from, OpenFlags::SQLITE_OPEN_READ_ONLY)?;
    let mut made = Connection::open(to)?;
    let backup = Backup::new(&source, &mut made)?;
    for _ in 0..TRIES {
        match backup.step(WHOLE)? {
            StepResult::Done => return Ok(()),
            _ => std::thread::sleep(PAUSE),
        }
    }
    Err(NotCopied::Busy)
}

pub(crate) fn copies(from: &Path, to: &Path) -> Result<(), NotCopied> {
    if let Some(folder) = to.parent() {
        fs::create_dir_all(folder)?;
    }
    let part = beside(to, HALF_WRITTEN);
    gone(&part)?;
    let made = steps(from, &part);
    if made.is_err() {
        gone(&part)?;
    }
    made?;
    fs::set_permissions(&part, fs::metadata(from)?.permissions())?;
    for end in BESIDE {
        gone(&beside(to, end))?;
    }
    fs::rename(&part, to)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ships(file: &Path) -> Vec<String> {
        let base = Connection::open(file).unwrap();
        let mut all = base.prepare("SELECT name FROM ships").unwrap();
        let all = all.query_map([], |row| row.get(0)).unwrap();
        all.map(Result::unwrap).collect()
    }

    fn harbor(file: &Path) -> Connection {
        let base = Connection::open(file).unwrap();
        base.pragma_update(None, "journal_mode", "WAL").unwrap();
        base.execute_batch("CREATE TABLE ships (name TEXT); INSERT INTO ships VALUES ('Aral');")
            .unwrap();
        base
    }

    #[test]
    fn a_base_is_known_by_what_it_holds_and_not_only_by_its_name() {
        let folder = tempfile::tempdir().unwrap();
        let root = folder.path();
        for inside in ["storage/deep", "node_modules/pkg", ".git"] {
            fs::create_dir_all(root.join(inside)).unwrap();
        }
        for file in [
            "dev.sqlite3",
            "storage/deep/app.db",
            "node_modules/pkg/its.db",
            ".git/index.db",
        ] {
            drop(harbor(&root.join(file)));
        }
        fs::write(root.join("notes.db"), "a list of ships").unwrap();
        fs::write(root.join("empty.db"), "").unwrap();
        assert_eq!(files_in(root), ["dev.sqlite3", "storage/deep/app.db"]);
    }

    #[test]
    fn a_base_in_use_is_copied_whole_and_goes_its_own_way() {
        let folder = tempfile::tempdir().unwrap();
        let (from, to) = (
            folder.path().join("dev.db"),
            folder.path().join("copy/data/dev.db"),
        );
        let open = harbor(&from);
        copies(&from, &to).unwrap();
        assert_eq!(ships(&to), ["Aral"], "also what stands in the WAL");
        open.execute("INSERT INTO ships VALUES ('Ishim')", [])
            .unwrap();
        let own = Connection::open(&to).unwrap();
        own.execute("DELETE FROM ships", []).unwrap();
        drop(own);
        assert_eq!(ships(&from), ["Aral", "Ishim"]);
        assert_eq!(ships(&to), [""; 0]);
        copies(&from, &to).unwrap();
        assert_eq!(ships(&to), ["Aral", "Ishim"], "made anew");
        let left: Vec<_> = fs::read_dir(to.parent().unwrap())
            .unwrap()
            .flatten()
            .filter(|it| it.file_name().to_string_lossy().contains("part"))
            .collect();
        assert!(left.is_empty(), "{left:?}");
    }

    #[test]
    fn a_base_that_cannot_be_read_leaves_the_old_copy() {
        let folder = tempfile::tempdir().unwrap();
        let (from, to) = (folder.path().join("dev.db"), folder.path().join("own.db"));
        drop(harbor(&to));
        assert!(copies(&from, &to).is_err());
        assert_eq!(ships(&to), ["Aral"]);
    }
}
