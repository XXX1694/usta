use std::collections::VecDeque;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::thread;
use std::time::Duration;

use anyhow::{Context as _, Result, bail};

use crate::files::yard;
use crate::ledger::Ledger;
use crate::limits::{Halt, Limits};
use crate::outcome::Outcome;
use crate::process;
use crate::room::sweep;
use crate::runner::{RESULT, one};
use crate::task::Task;
use crate::variant::Variant;

const ASIDE: &str = "aside";
const STOP: &str = "stop";
const MOST_FAULTS: usize = 5;
const SECONDS_AFTER_A_FAULT: u32 = 60;

#[derive(Clone, Debug)]
pub struct Settings {
    pub out: PathBuf,
    pub model: String,
    pub effort: String,
    pub parallel: usize,
    pub with_plugins: bool,
    pub plan_most: u32,
    pub dry: bool,
}

#[derive(Clone, Debug)]
pub struct Job {
    pub task: Task,
    pub variant: Variant,
    pub repeat: u32,
    pub folder: PathBuf,
}

impl Job {
    pub fn of(out: &Path, task: &Task, variant: &Variant, repeat: u32) -> Self {
        let name = format!("{}--{}--{repeat}", task.id, variant.folder_name());
        Self {
            task: task.clone(),
            variant: variant.clone(),
            repeat,
            folder: out.join(name),
        }
    }

    pub fn name(&self) -> String {
        format!("{} {} #{}", self.task.id, self.variant.name, self.repeat)
    }

    fn done(&self) -> Option<Outcome> {
        let text = fs::read_to_string(self.folder.join(RESULT)).ok()?;
        serde_json::from_str(&text).ok()
    }

    fn set_aside(&self) -> Result<()> {
        let shelf = self.folder.with_file_name(ASIDE);
        fs::create_dir_all(&shelf)?;
        let name = self.folder.file_name().context("a run has no name")?;
        let kept = shelf.join(format!(
            "{}--{}",
            name.to_string_lossy(),
            std::process::id()
        ));
        fs::rename(&self.folder, kept).with_context(|| format!("setting {:?} aside", self.folder))
    }
}

fn waiting(jobs: Vec<Job>, dry: bool) -> Result<Vec<Job>> {
    let mut waiting: Vec<Job> = Vec::new();
    for job in jobs {
        if waiting.iter().any(|known| known.folder == job.folder) {
            continue;
        }
        match job.done() {
            Some(outcome) if !outcome.peeked => continue,
            Some(_) if !dry => job.set_aside()?,
            _ => {}
        }
        waiting.push(job);
    }
    Ok(waiting)
}

pub fn work(settings: &Settings, jobs: Vec<Job>) -> Result<()> {
    let jobs = waiting(jobs, settings.dry)?;
    let ledger = Ledger::beside(&settings.out);
    let live: usize = jobs.iter().map(|job| job.task.runs()).sum();
    println!(
        "{live} live runs to go, {} of {} are used",
        ledger.used(),
        ledger.most()
    );
    if settings.dry {
        for job in &jobs {
            println!("  {} for {} minutes at most", job.name(), job.task.minutes);
        }
        return Ok(());
    }
    let swept = sweep(&yard()?);
    if swept > 0 {
        println!("{swept} folders of a bench that fell are cleared away");
    }
    process::listen_for_a_stop();
    let crew = Crew {
        settings,
        limits: Limits::new(&settings.out, settings.plan_most),
        ledger,
        waiting: Mutex::new(jobs.iter().collect()),
        done: AtomicUsize::new(0),
        faults: AtomicUsize::new(0),
        halted: AtomicBool::new(false),
        all: jobs.len(),
    };
    thread::scope(|scope| {
        for _ in 0..settings.parallel.min(jobs.len()) {
            scope.spawn(|| crew.work());
        }
    });
    if crew.done.into_inner() < jobs.len() {
        bail!("not everything ran; start the same command again to go on");
    }
    Ok(())
}

struct Crew<'a> {
    settings: &'a Settings,
    limits: Limits,
    ledger: Ledger,
    waiting: Mutex<VecDeque<&'a Job>>,
    done: AtomicUsize,
    faults: AtomicUsize,
    halted: AtomicBool,
    all: usize,
}

impl<'a> Crew<'a> {
    fn stops(&self) -> bool {
        self.halted.load(Ordering::Relaxed)
            || process::is_asked_to_stop()
            || self.settings.out.join(STOP).exists()
    }

    fn next(&self) -> Option<&'a Job> {
        self.waiting.lock().ok()?.pop_front()
    }

    fn work(&self) {
        while !self.stops() {
            let Some(job) = self.next() else {
                return;
            };
            let ran = self
                .limits
                .allow()
                .and_then(|()| one(self.settings, job, &self.ledger, &self.limits));
            match ran {
                Ok(told) => {
                    let done = self.done.fetch_add(1, Ordering::Relaxed) + 1;
                    println!("{told}, {done} of {}", self.all);
                }
                Err(error) => self.did_not_run(job, &error),
            }
        }
    }

    fn did_not_run(&self, job: &'a Job, error: &anyhow::Error) {
        println!("{} did not run: {error:#}", job.name());
        let faults = self.faults.fetch_add(1, Ordering::Relaxed) + 1;
        if error.downcast_ref::<Halt>().is_some() || faults >= MOST_FAULTS {
            self.halted.store(true, Ordering::Relaxed);
            return;
        }
        for _ in 0..SECONDS_AFTER_A_FAULT {
            if self.stops() {
                return;
            }
            thread::sleep(Duration::from_secs(1));
        }
        if let Ok(mut waiting) = self.waiting.lock() {
            waiting.push_back(job);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn job(out: &Path, repeat: u32) -> Job {
        let task = Task::chosen("rs-ledger").unwrap().remove(0);
        Job::of(
            out,
            &task,
            &Variant::named("after:small", None).unwrap(),
            repeat,
        )
    }

    fn finish(job: &Job, peeked: bool) {
        let mut outcome = Outcome::sample("rs-ledger", "after:small", job.repeat, true);
        outcome.peeked = peeked;
        fs::create_dir_all(&job.folder).unwrap();
        let text = serde_json::to_string(&outcome).unwrap();
        fs::write(job.folder.join(RESULT), text).unwrap();
    }

    #[test]
    fn what_ran_is_not_run_again_and_what_broke_off_is() {
        let out = tempfile::tempdir().unwrap();
        let jobs: Vec<Job> = (1..=3).map(|repeat| job(out.path(), repeat)).collect();
        finish(&jobs[0], false);
        fs::create_dir_all(&jobs[1].folder).unwrap();
        fs::write(jobs[1].folder.join("stream.jsonl"), "{\"type\":\"sys").unwrap();
        let twice = [jobs.clone(), jobs].concat();
        let left: Vec<u32> = waiting(twice, false)
            .unwrap()
            .iter()
            .map(|it| it.repeat)
            .collect();
        assert_eq!(left, [2, 3]);
    }

    #[test]
    fn a_run_that_looked_up_the_answer_is_kept_aside_and_run_anew() {
        let out = tempfile::tempdir().unwrap();
        let first = job(out.path(), 1);
        finish(&first, true);
        assert_eq!(waiting(vec![first.clone()], true).unwrap().len(), 1);
        assert!(first.folder.exists());
        assert_eq!(waiting(vec![first.clone()], false).unwrap().len(), 1);
        assert!(!first.folder.exists());
        assert_eq!(fs::read_dir(out.path().join(ASIDE)).unwrap().count(), 1);
    }
}
