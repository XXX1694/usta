use std::collections::HashSet;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use crate::safe::{private_folder, replace_as};

const FOLDER: &str = "quiet";
const MOST: usize = 500;
const PRIVATE: u32 = 0o600;

fn file(home: &Path, project: &str) -> PathBuf {
    home.join(FOLDER).join(format!("{project}.txt"))
}

pub fn kept_quiet(home: &Path, project: &str) -> HashSet<String> {
    let text = fs::read_to_string(file(home, project)).unwrap_or_default();
    text.lines().map(str::to_owned).collect()
}

pub fn keep_quiet(home: &Path, project: &str, mark: &str) -> io::Result<()> {
    let file = file(home, project);
    let text = fs::read_to_string(&file).unwrap_or_default();
    let mut marks: Vec<&str> = text.lines().filter(|known| *known != mark).collect();
    marks.push(mark);
    let spare = marks.len().saturating_sub(MOST);
    private_folder(&home.join(FOLDER))?;
    let text = format!("{}\n", marks[spare..].join("\n"));
    replace_as(&file, text.as_bytes(), Some(PRIVATE))
}
