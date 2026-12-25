use std::fs;
use std::path::{Path, PathBuf};

use ade_project::Check;
use anyhow::{Context as _, Result, bail};
use serde::Deserialize;

use crate::files::{ROOT_VARIABLE, root};

const TASKS: &str = "crates/ade-bench/tasks";
const FILE: &str = "task.toml";
const SHELVES: [&str; 6] = ["open", "closed", "hard", "hard-closed", "chain", "all"];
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
    #[serde(default)]
    pub parts: Vec<String>,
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
        for part in task.parts.clone() {
            task.goes_on_with(&Self::load(&folder.with_file_name(&part))?);
        }
        Ok(task)
    }

    fn goes_on_with(&mut self, part: &Task) {
        let prompt = part.prompt.trim();
        self.prompt = format!("{}\n\n## {}\n\n{prompt}\n", self.prompt.trim(), part.id);
        for check in &part.checks {
            let name = format!("{} {}", part.id, check.name);
            let line = format!("cd {} && {}", part.id, check.run);
            self.checks.push(Check::new(name, line));
        }
    }

    pub fn runs(&self) -> usize {
        self.parts.len().max(1)
    }

    pub fn all() -> Result<Vec<Self>> {
        let mut tasks = Vec::new();
        let shelves = root().join(TASKS);
        let entries = fs::read_dir(&shelves).with_context(|| {
            format!("no tasks in {shelves:?}: {ROOT_VARIABLE} names the repository of Usta")
        })?;
        for entry in entries {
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
        if !self.parts.is_empty() {
            return "chain";
        }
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
    fn a_long_session_is_made_of_tasks_that_are_there() {
        let chain = Task::chosen("usta-chain").unwrap().remove(0);
        assert_eq!((chain.runs(), chain.shelf()), (4, "chain"));
        for part in &chain.parts {
            let alone = Task::chosen(part).unwrap().remove(0);
            assert!(chain.prompt.contains(alone.prompt.trim()));
            assert_eq!(alone.runs(), 1);
        }
        assert_eq!(chain.checks.len(), 4);
        assert_eq!(
            chain.checks[0].run,
            "cd usta-points && cargo test --quiet -p ade-git"
        );
        assert!(
            Task::chosen("hard")
                .unwrap()
                .iter()
                .all(|it| it.runs() == 1)
        );
    }

    #[test]
    fn a_task_nobody_wrote_is_refused() {
        assert!(Task::chosen("fly-to-the-moon").is_err());
        assert_eq!(Task::chosen("closed").unwrap().len(), 3);
    }
}
