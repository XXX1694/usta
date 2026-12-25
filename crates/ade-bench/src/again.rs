use std::fs;
use std::path::Path;

use anyhow::{Context as _, Result};

use crate::files::{git, start_repository, yard};
use crate::judge::judge;
use crate::outcome::Outcome;
use crate::runner::{CHANGE, RESULT};
use crate::task::Task;

pub fn judge_again(runs: &Path) -> Result<()> {
    let mut folders: Vec<_> = fs::read_dir(runs)
        .with_context(|| format!("reading {runs:?}"))?
        .filter_map(|entry| Some(entry.ok()?.path()))
        .filter(|folder| folder.join(RESULT).is_file())
        .collect();
    folders.sort();
    for folder in folders {
        one(&folder).with_context(|| format!("judging {folder:?} again"))?;
    }
    Ok(())
}

fn one(folder: &Path) -> Result<()> {
    let result = folder.join(RESULT);
    let mut outcome: Outcome = serde_json::from_str(&fs::read_to_string(&result)?)?;
    let tasks = Task::chosen(&outcome.task)?;
    let task = tasks.first().context("the task is gone")?;
    let room = yard()?.join(format!("again-{}-{}", std::process::id(), outcome.task));
    let repo = room.join("repo");
    let base = start_repository(&task.folder, &repo)?;
    let change = folder.join(CHANGE).canonicalize()?;
    if fs::metadata(&change)?.len() > 0 {
        let path = change.to_string_lossy();
        let end = format!("{}\n", fs::read_to_string(&change)?.trim_end_matches('\n'));
        fs::write(&change, end)?;
        git(&repo, &["apply", "--whitespace=nowarn", &path])?;
    }
    let verdict = judge(task, &repo, &base, &outcome.told.reply, &room)?;
    fs::remove_dir_all(&room)?;
    let told = |score: Option<crate::outcome::Score>, solved: bool| match score {
        Some(score) => score.to_string(),
        None => solved.to_string(),
    };
    println!(
        "{} {} #{}: {} before, {} now",
        outcome.task,
        outcome.variant,
        outcome.repeat,
        told(outcome.score, outcome.solved),
        told(verdict.score, verdict.solved)
    );
    outcome.solved = verdict.solved;
    outcome.score = verdict.score;
    outcome.parts = verdict.parts;
    outcome.wrong = verdict.wrong;
    fs::write(&result, serde_json::to_string_pretty(&outcome)?)?;
    Ok(())
}
