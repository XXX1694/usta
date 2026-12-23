use std::fs;
use std::path::{Path, PathBuf};

use ade_project::Check;
use anyhow::{Context as _, Result, bail};
use serde::Deserialize;

const TASKS: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tasks");
const FILE: &str = "task.toml";
const SHELVES: [&str; 5] = ["open", "closed", "hard", "hard-closed", "all"];
const STATUS_LINE: &str = "\n\nEnd your last message with one line that says how it went: \
`STATUS: done`, `STATUS: nothing to change` or `STATUS: blocked`.";

#[derive(Clone, Debug, Deserialize)]
pub struct Task {
    #[serde(skip)]
    pub id: String,
    #[serde(skip)]
    pub folder: PathBuf,
    pub title: String,
    pub kind: String,
    pub language: String,
    #[serde(default)]
    pub closed: bool,
    #[serde(default)]
    pub hard: bool,
    pub minutes: u64,
    pub budget_usd: f64,
    pub prompt: String,
    #[serde(default, rename = "check")]
    pub checks: Vec<Check>,
}

impl Task {
    pub fn load(folder: &Path) -> Result<Self> {
        let path = folder.join(FILE);
        let text = fs::read_to_string(&path).with_context(|| format!("reading {path:?}"))?;
        let mut task: Task = toml::from_str(&text).with_context(|| format!("in {path:?}"))?;
        task.id = folder
            .file_name()
            .map(|name| name.to_string_lossy().into_owned())
            .context("a task folder has no name")?;
        task.folder = folder.to_path_buf();
        Ok(task)
    }

    pub fn all() -> Result<Vec<Self>> {
        let mut tasks = Vec::new();
        for entry in fs::read_dir(TASKS).context("reading the tasks")? {
            let folder = entry?.path();
            if folder.join(FILE).is_file() {
                tasks.push(Self::load(&folder)?);
            }
        }
        tasks.sort_by(|a, b| (a.hard, a.closed, &a.id).cmp(&(b.hard, b.closed, &b.id)));
        Ok(tasks)
    }

    pub fn chosen(which: &str) -> Result<Vec<Self>> {
        let tasks = Self::all()?;
        let names = crate::arguments::listed(which);
        for name in &names {
            let known =
                SHELVES.contains(&name.as_str()) || tasks.iter().any(|task| task.id == *name);
            if !known {
                bail!("there is no task {name}");
            }
        }
        Ok(tasks
            .into_iter()
            .filter(|task| {
                names
                    .iter()
                    .any(|name| name == "all" || *name == task.shelf() || *name == task.id)
            })
            .collect())
    }

    pub fn shelf(&self) -> &'static str {
        match (self.hard, self.closed) {
            (false, false) => "open",
            (false, true) => "closed",
            (true, false) => "hard",
            (true, true) => "hard-closed",
        }
    }

    pub fn told(&self) -> String {
        format!("{}{STATUS_LINE}", self.prompt.trim())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn seven_tasks_are_open_and_three_are_closed() {
        assert_eq!(Task::chosen("open").unwrap().len(), 7);
        assert_eq!(Task::chosen("closed").unwrap().len(), 3);
        for task in &Task::all().unwrap() {
            assert!(!task.checks.is_empty(), "{} has no checks", task.id);
            assert!(task.folder.join("check/check.sh").is_file(), "{}", task.id);
            assert!(task.folder.join("solution").is_dir(), "{}", task.id);
        }
    }

    #[test]
    fn a_task_nobody_wrote_is_refused() {
        assert!(Task::chosen("fly-to-the-moon").is_err());
        assert_eq!(Task::chosen("closed").unwrap().len(), 3);
    }
}
