use std::fs;
use std::io::{ErrorKind, Write as _};
use std::path::{Path, PathBuf};

use crate::reading::read;
use crate::scenario::Scenario;
use crate::writing::write;

const FOLDER: &str = ".ade/scenarios";
const KIND: &str = "toml";
const LONGEST_FILE: u64 = 256 * 1024;
const OUTSIDE: &str = "the folder .ade/scenarios leads outside the project";

#[derive(Clone, Debug)]
pub struct Shelf {
    root: PathBuf,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Kept {
    pub file: String,
    pub scenario: Result<Scenario, String>,
}

pub fn file_name(name: &str) -> String {
    let words: Vec<String> = name
        .split(|letter: char| !letter.is_alphanumeric())
        .filter(|word| !word.is_empty())
        .map(str::to_lowercase)
        .collect();
    words.join("-")
}

impl Shelf {
    pub fn of(project: &Path) -> Self {
        Self {
            root: project.to_path_buf(),
        }
    }

    fn folder(&self) -> Result<PathBuf, String> {
        let folder = self.root.join(FOLDER);
        let root = self
            .root
            .canonicalize()
            .map_err(|error| error.to_string())?;
        let mut there: &Path = &folder;
        while fs::symlink_metadata(there).is_err() {
            there = there.parent().ok_or(OUTSIDE)?;
        }
        let there = there.canonicalize().map_err(|_| OUTSIDE)?;
        if there.starts_with(root) {
            Ok(folder)
        } else {
            Err(OUTSIDE.to_owned())
        }
    }

    pub fn all(&self) -> Result<Vec<Kept>, String> {
        let entries = match fs::read_dir(self.folder()?) {
            Ok(entries) => entries,
            Err(error) if error.kind() == ErrorKind::NotFound => return Ok(Vec::new()),
            Err(error) => return Err(error.to_string()),
        };
        let mut files: Vec<PathBuf> = entries
            .filter_map(|entry| Some(entry.ok()?.path()))
            .filter(|path| path.extension().is_some_and(|kind| kind == KIND))
            .collect();
        files.sort();
        Ok(files
            .iter()
            .map(|path| Kept {
                file: stem(path),
                scenario: load(path),
            })
            .collect())
    }

    pub fn get(&self, name: &str) -> Result<Scenario, String> {
        let wanted = file_name(name);
        let path = self.folder()?.join(format!("{wanted}.{KIND}"));
        if !wanted.is_empty() && path.is_file() {
            return load(&path);
        }
        let known: Vec<String> = self.all()?.into_iter().map(|kept| kept.file).collect();
        Err(if known.is_empty() {
            "This project has no scenarios yet. Finish a verification run, then call \
             scenario_save."
                .to_owned()
        } else {
            format!("There is no scenario {name}. Known: {}.", known.join(", "))
        })
    }

    pub fn put(&self, scenario: &Scenario, replace: bool) -> Result<PathBuf, String> {
        let name = file_name(&scenario.name);
        if name.is_empty() {
            return Err("A scenario needs a name with letters in it.".to_owned());
        }
        let folder = self.folder()?;
        fs::create_dir_all(&folder).map_err(|error| error.to_string())?;
        let path = folder.join(format!("{name}.{KIND}"));
        if path.exists() && !replace {
            return Err(format!(
                "There is already a scenario {name}. Save under another name, or pass replace."
            ));
        }
        let mut fresh = tempfile::NamedTempFile::new_in(&folder).map_err(|it| it.to_string())?;
        fresh
            .write_all(write(scenario).as_bytes())
            .map_err(|error| error.to_string())?;
        fresh.persist(&path).map_err(|error| error.to_string())?;
        Ok(path)
    }
}

fn stem(path: &Path) -> String {
    path.file_stem()
        .map(|stem| stem.to_string_lossy().into_owned())
        .unwrap_or_default()
}

fn load(path: &Path) -> Result<Scenario, String> {
    let size = fs::metadata(path).map_err(|error| error.to_string())?.len();
    if size > LONGEST_FILE {
        return Err("the file is too long for a scenario".to_owned());
    }
    let text = fs::read_to_string(path).map_err(|error| error.to_string())?;
    let file = format!("{}.{KIND}", stem(path));
    read(&file, &text).map_err(|error| error.to_string())
}
