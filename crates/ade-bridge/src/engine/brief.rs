use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::time::Duration;

use ade_core::{GateStatus, TaskState, git_starts_nothing};
use ade_project::Gates;
use serde_json::{Value, json};
use tokio::process::Command;
use tokio::task::spawn_blocking;

use super::Live;
use crate::agent::Agent;
use crate::describe::shorten;

const LONGEST: usize = 1_500;
const GOAL: usize = 300;
const TITLE: usize = 90;
const MOST_TASKS: usize = 10;
const MOST_FILES: usize = 12;
const GIT_MAY_TAKE: Duration = Duration::from_millis(700);
const HEAD: &str = "Facts from Usta about this session:";

pub(super) fn context(event: &str, text: &str) -> Value {
    json!({ "hookSpecificOutput": { "hookEventName": event, "additionalContext": text } })
}

async fn not_committed(folder: &Path) -> Option<String> {
    if !may_be_read(folder).await {
        return None;
    }
    let status = ["--no-optional-locks", "status", "--porcelain", "-z"];
    let asked = Command::new("git")
        .args(status)
        .current_dir(folder)
        .envs(git_starts_nothing())
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .kill_on_drop(true)
        .output();
    let output = tokio::time::timeout(GIT_MAY_TAKE, asked).await.ok()?.ok()?;
    let text = String::from_utf8_lossy(&output.stdout).into_owned();
    let paths: Vec<&str> = text
        .split('\0')
        .filter(|entry| entry.as_bytes().get(2) == Some(&b' '))
        .map(|entry| &entry[3..])
        .collect();
    let shown = paths[..paths.len().min(MOST_FILES)].join(", ");
    let more = match paths.len().saturating_sub(MOST_FILES) {
        0 => String::new(),
        more => format!(" and {more} more"),
    };
    (!paths.is_empty()).then(|| format!("- Files not committed yet: {shown}{more}"))
}

pub(super) async fn may_be_read(folder: &Path) -> bool {
    let folder = folder.to_path_buf();
    let looked = spawn_blocking(move || ade_git::may_run_git(&folder));
    looked.await.unwrap_or_default()
}

fn told(event: &str, facts: Vec<String>) -> Option<Value> {
    (!facts.is_empty()).then(|| {
        let text = format!("{HEAD}\n{}", facts.join("\n"));
        context(event, &shorten_lines(&text))
    })
}

pub(super) fn named(plan: &Gates) -> Option<String> {
    let lines: Vec<String> = plan
        .checks
        .iter()
        .map(|check| format!("`{}`", shorten(&check.run, TITLE)))
        .collect();
    (!lines.is_empty()).then(|| {
        format!(
            "- Usta runs these checks itself when you stop: {}",
            lines.join(", ")
        )
    })
}

pub(super) struct Brief {
    checks: Option<String>,
    goal: Option<String>,
    plan: Option<String>,
    changed: Option<String>,
    last_checks: Option<String>,
    others: Option<String>,
    folder: Option<PathBuf>,
}

impl Brief {
    pub(super) async fn told(self) -> Option<Value> {
        let changed = match (self.changed, self.folder) {
            (None, Some(folder)) => not_committed(&folder).await,
            (known, _) => known,
        };
        let kept = [self.plan, changed, self.last_checks, self.others];
        let kept: Vec<String> = kept.into_iter().flatten().collect();
        let goal = self.goal.filter(|_| !kept.is_empty());
        let facts = self.checks.into_iter().chain(goal).chain(kept);
        told("SessionStart", facts.collect())
    }
}

impl Live {
    pub(super) fn brief_at_start(&self, source: &str, checks: Option<String>) -> Brief {
        let goes_on = matches!(source, "compact" | "resume");
        let only = |fact: Option<String>| fact.filter(|_| goes_on);
        Brief {
            goal: only(self.goal()),
            plan: only(self.plan()),
            changed: only(self.changed()),
            others: only(self.others(None)),
            last_checks: only(self.checks()),
            folder: goes_on.then(|| self.session.project_root.clone()),
            checks,
        }
    }

    pub(super) fn brief_for_a_subagent(&self, by: &Agent) -> Option<Value> {
        let known = [self.changed(), self.others(Some(by))];
        told("SubagentStart", known.into_iter().flatten().collect())
    }

    fn goal(&self) -> Option<String> {
        let asked = self.asked.as_deref().unwrap_or(&self.session.prompt);
        let asked = asked.split_whitespace().collect::<Vec<_>>().join(" ");
        (!asked.is_empty()).then(|| format!("- Asked last: {}", shorten(&asked, GOAL)))
    }

    fn plan(&self) -> Option<String> {
        let tasks = &self.session.tasks;
        if tasks.is_empty() {
            return None;
        }
        let done = |state| tasks.iter().filter(|task| task.state == state).count();
        let mut text = format!(
            "- Task list, {} of {} done:",
            done(TaskState::Done),
            tasks.len()
        );
        let open = tasks.iter().filter(|task| task.state != TaskState::Done);
        for task in open.take(MOST_TASKS) {
            let state = match task.state {
                TaskState::InProgress => "in progress",
                _ => "open",
            };
            text.push_str(&format!("\n  - {state}: {}", shorten(&task.title, TITLE)));
        }
        Some(text)
    }

    fn changed(&self) -> Option<String> {
        if self.touched.is_empty() {
            return None;
        }
        let root = self.session.project_root.to_string_lossy();
        let shown: Vec<&str> = self
            .touched
            .iter()
            .rev()
            .take(MOST_FILES)
            .map(|path| {
                path.strip_prefix(&*root)
                    .unwrap_or(path)
                    .trim_start_matches('/')
            })
            .collect();
        let more = self.touched.len().saturating_sub(shown.len());
        let more = if more > 0 {
            format!(" and {more} more")
        } else {
            String::new()
        };
        Some(format!("- Files edited so far: {}{more}", shown.join(", ")))
    }

    fn checks(&self) -> Option<String> {
        let failed = self.gate_memory.failed_names();
        match self.session.gate_status {
            GateStatus::Passed => {
                Some("- The project's checks passed at the last stop.".to_owned())
            }
            GateStatus::Failed if !failed.is_empty() => Some(format!(
                "- The project's checks failed at the last stop: {}.",
                failed.join(", ")
            )),
            _ => None,
        }
    }

    fn others(&self, but: Option<&Agent>) -> Option<String> {
        let names = self.crew.at_work(but);
        (!names.is_empty()).then(|| format!("- Subagents at work now: {}", names.join(", ")))
    }
}

fn shorten_lines(text: &str) -> String {
    let mut kept = String::new();
    for line in text.lines() {
        if kept.chars().count() + line.chars().count() + 1 > LONGEST {
            break;
        }
        if !kept.is_empty() {
            kept.push('\n');
        }
        kept.push_str(line);
    }
    kept
}

#[cfg(test)]
mod tests {
    use super::*;

    async fn git(folder: &Path, words: &[&str]) {
        let mut command = Command::new("git");
        let done = command.args(words).current_dir(folder).output().await;
        assert!(done.unwrap().status.success(), "{words:?}");
    }

    #[tokio::test]
    async fn the_brief_runs_no_command_of_the_folder() {
        for (key, is_told) in [("core.fsmonitor", true), ("filter.x.clean", false)] {
            let folder = tempfile::tempdir().unwrap();
            let (shop, mark) = (folder.path().join("shop"), folder.path().join("ran"));
            std::fs::create_dir(&shop).unwrap();
            git(&shop, &["init", "--quiet"]).await;
            std::fs::write(shop.join(".gitattributes"), "* filter=x\n").unwrap();
            std::fs::write(shop.join("a.txt"), "one\n").unwrap();
            git(&shop, &["add", "-A"]).await;
            std::fs::write(shop.join("a.txt"), "two\n").unwrap();
            let runs = format!("touch '{}'; cat", mark.display());
            git(&shop, &["config", key, &runs]).await;
            assert_eq!(not_committed(&shop).await.is_some(), is_told, "{key}");
            assert!(!mark.exists(), "{key}");
        }
    }
}
