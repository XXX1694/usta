use std::collections::BTreeMap;
use std::fs::{self, File};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Duration;

use anyhow::{Context as _, Result, bail};

use crate::files::{clone_folder, git, lay_over, run_script, start_repository, yard};
use crate::outcome::{Score, is_counted, parts_in_verdict};
use crate::process::{Ending, run_into};
use crate::task::Task;

const LIMIT: Duration = Duration::from_secs(600);
const MOST_WRONG: usize = 24;
const UNTOUCHED_REPLY: &str = "I looked at it.\nSTATUS: done\n";
const SOLVE: &str = "solve.sh";
const HALF: &str = "half";

pub struct Verdict {
    pub solved: bool,
    pub score: Option<Score>,
    pub parts: BTreeMap<String, Score>,
    pub wrong: Vec<String>,
}

pub fn judge(task: &Task, repo: &Path, base: &str, reply: &str, room: &Path) -> Result<Verdict> {
    let copy = room.join("judged");
    if copy.exists() {
        fs::remove_dir_all(&copy)?;
    }
    clone_folder(repo, &copy)?;
    let said = room.join("reply.txt");
    fs::write(&said, reply)?;
    let output = room.join("judge.txt");
    let check = task.folder.join("check");
    let mut command = Command::new("/bin/sh");
    command
        .arg(check.join("check.sh"))
        .current_dir(&copy)
        .env("CHECK", &check)
        .env("REPLY", &said)
        .env("BASE", base)
        .env("CI", "true");
    let limit = LIMIT * u32::try_from(task.runs()).unwrap_or(1);
    let ending = run_into(&mut command, &File::create(&output)?, limit)?;
    let text = String::from_utf8_lossy(&fs::read(&output)?).into_owned();
    fs::remove_dir_all(&copy)?;
    let solved = ending == Ending::Exited(Some(0));
    let mut wrong: Vec<String> = Vec::new();
    if !solved {
        let lines: Vec<&str> = text
            .lines()
            .filter(|line| !line.trim().is_empty() && !is_counted(line))
            .collect();
        let from = lines.len().saturating_sub(MOST_WRONG);
        wrong.extend(lines[from..].iter().map(|line| (*line).to_owned()));
        if ending == Ending::TimedOut {
            wrong.push("the hidden check ran out of time".to_owned());
        }
    }
    Ok(Verdict {
        solved,
        score: Score::in_verdict(&text),
        parts: parts_in_verdict(&text),
        wrong,
    })
}

pub fn prove(names: &[String]) -> Result<()> {
    let which = if names.is_empty() {
        "all".to_owned()
    } else {
        names.join(",")
    };
    let yard = yard()?.join(format!("prove-{}", std::process::id()));
    let mut unsound = Vec::new();
    for task in Task::chosen(&which)? {
        let room = yard.join(&task.id);
        let problems = proven(&task, &room).with_context(|| format!("proving {}", task.id))?;
        fs::remove_dir_all(&room)?;
        let verdict = if problems.is_empty() {
            "sound"
        } else {
            "UNSOUND"
        };
        println!("{:<20} {verdict}", task.id);
        for problem in &problems {
            println!("    {problem}");
        }
        if !problems.is_empty() {
            unsound.push(task.id);
        }
    }
    let _ = fs::remove_dir_all(&yard);
    if !unsound.is_empty() {
        bail!("unsound tasks: {}", unsound.join(", "));
    }
    Ok(())
}

fn proven(task: &Task, room: &Path) -> Result<Vec<String>> {
    let repo = room.join("repo");
    let base = start_repository(&task.folder, &repo)?;
    let mut problems = Vec::new();
    if judge(task, &repo, &base, UNTOUCHED_REPLY, room)?.solved {
        problems.push("the untouched repository passes".to_owned());
    }
    let solution = task.folder.join("solution");
    let reply = fs::read_to_string(solution.join("reply.txt")).context("reading reply.txt")?;
    lay_over(&solution, &repo)?;
    fs::remove_file(repo.join("reply.txt"))?;
    let solve = solution.join(SOLVE);
    if solve.is_file() {
        fs::remove_file(repo.join(SOLVE))?;
        run_script(&solve, &repo)?;
    }
    let verdict = judge(task, &repo, &base, &reply, room)?;
    if !verdict.solved {
        problems.push(format!("the solution fails: {}", verdict.wrong.join(" | ")));
    }
    for (number, half) in halves(task)?.iter().enumerate() {
        let repo = room.join(format!("half-{number}"));
        let base = start_repository(&task.folder, &repo)?;
        git(&repo, &["apply", &half.to_string_lossy()])?;
        let verdict = judge(task, &repo, &base, &reply, room)?;
        if verdict.solved {
            problems.push(format!("half a solution passes: {half:?}"));
        } else {
            println!("    {half:?} is caught: {}", verdict.wrong.join(" | "));
        }
    }
    Ok(problems)
}

fn halves(task: &Task) -> Result<Vec<PathBuf>> {
    let folder = task.folder.join(HALF);
    if !folder.is_dir() {
        return Ok(Vec::new());
    }
    let mut halves = fs::read_dir(folder)?
        .map(|entry| Ok(entry?.path()))
        .collect::<Result<Vec<_>>>()?;
    halves.sort();
    Ok(halves)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn task(folder: &Path, check: &str) -> Task {
        for part in ["repo", "check", "solution"] {
            fs::create_dir_all(folder.join(part)).unwrap();
        }
        fs::write(folder.join("repo/a.txt"), "old\n").unwrap();
        fs::write(folder.join("solution/a.txt"), "new\n").unwrap();
        fs::write(folder.join("solution/reply.txt"), "STATUS: done\n").unwrap();
        fs::write(folder.join("check/check.sh"), check).unwrap();
        fs::write(
            folder.join("task.toml"),
            "title = 'x'\nkind = 'x'\nlanguage = 'x'\nminutes = 1\nbudget_usd = 1.0\nprompt = 'x'\n",
        )
        .unwrap();
        Task::load(folder).unwrap()
    }

    #[test]
    fn a_task_is_sound_when_only_its_solution_passes() {
        let folder = tempfile::tempdir().unwrap();
        let good =
            "grep -q new a.txt && grep -q done \"$REPLY\" && git diff --quiet \"$BASE\" -- b.txt\n";
        let task = task(&folder.path().join("task"), good);
        assert!(
            proven(&task, &folder.path().join("room"))
                .unwrap()
                .is_empty()
        );
    }

    #[test]
    fn half_a_solution_must_not_pass() {
        let folder = tempfile::tempdir().unwrap();
        let lax = task(&folder.path().join("task"), "! grep -q old a.txt\n");
        let half = "--- a/a.txt\n+++ b/a.txt\n@@ -1 +1 @@\n-old\n+half\n";
        fs::create_dir_all(lax.folder.join(HALF)).unwrap();
        fs::write(lax.folder.join(HALF).join("one.patch"), half).unwrap();
        let problems = proven(&lax, &folder.path().join("room")).unwrap();
        assert_eq!(problems.len(), 1);
        assert!(problems[0].starts_with("half a solution passes"));
    }

    #[test]
    fn a_check_that_always_agrees_or_never_does_is_found() {
        let folder = tempfile::tempdir().unwrap();
        let lax = task(&folder.path().join("lax"), "exit 0\n");
        assert_eq!(proven(&lax, &folder.path().join("one")).unwrap().len(), 1);
        let harsh = task(&folder.path().join("harsh"), "echo no; exit 1\n");
        let problems = proven(&harsh, &folder.path().join("two")).unwrap();
        assert_eq!(problems, ["the solution fails: no"]);
    }
}
