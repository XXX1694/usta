use std::fs::{self, File};
use std::io::{BufRead as _, BufReader, Write as _};
use std::path::{Path, PathBuf};
use std::process::{ChildStdin, Command, Stdio};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::thread;
use std::time::{Duration, Instant};

use anyhow::{Context as _, Result, bail};

use crate::claude::{Agent, Launch};
use crate::files::{clone_folder, git, sources, start_repository, yard};
use crate::host::TRACE;
use crate::judge::judge;
use crate::ledger::Ledger;
use crate::outcome::{Claim, Outcome, Watched};
use crate::process::{Ending, Group, run_into};
use crate::report;
use crate::stream;
use crate::task::Task;
use crate::variant::Variant;

pub const RESULT: &str = "result.json";
pub const CHANGE: &str = "change.diff";

#[derive(Clone, Debug)]
pub struct Plan {
    pub out: PathBuf,
    pub tasks: String,
    pub variants: Vec<Variant>,
    pub repeats: u32,
    pub model: String,
    pub effort: String,
    pub parallel: usize,
    pub with_plugins: bool,
}

struct Job {
    task: Task,
    variant: Variant,
    repeat: u32,
    folder: PathBuf,
}

impl Job {
    fn name(&self) -> String {
        format!("{} {} #{}", self.task.id, self.variant.name, self.repeat)
    }
}

pub fn list() -> Result<()> {
    for task in Task::all()? {
        let shelf = task.shelf();
        println!(
            "{:<20} {:<11} {:<11} {:<17} {}",
            task.id, shelf, task.language, task.kind, task.title
        );
    }
    Ok(())
}

fn jobs(plan: &Plan) -> Result<Vec<Job>> {
    let tasks = Task::chosen(&plan.tasks)?;
    let mut jobs = Vec::new();
    for repeat in 1..=plan.repeats {
        for task in &tasks {
            for variant in &plan.variants {
                let name = format!("{}--{}--{repeat}", task.id, variant.folder_name());
                let folder = plan.out.join(name);
                if folder.join(RESULT).is_file() {
                    continue;
                }
                jobs.push(Job {
                    task: task.clone(),
                    variant: variant.clone(),
                    repeat,
                    folder,
                });
            }
        }
    }
    Ok(jobs)
}

pub fn run(plan: &Plan) -> Result<()> {
    fs::create_dir_all(&plan.out)?;
    let out = plan.out.canonicalize()?;
    let plan = &Plan {
        out: out.clone(),
        ..plan.clone()
    };
    let jobs = jobs(plan)?;
    let ledger = Ledger::beside(&out);
    println!(
        "{} runs to go, {} live runs so far",
        jobs.len(),
        ledger.used()
    );
    let next = AtomicUsize::new(0);
    let stopped = AtomicBool::new(false);
    thread::scope(|scope| {
        for _ in 0..plan.parallel.min(jobs.len()) {
            scope.spawn(|| {
                while !stopped.load(Ordering::Relaxed) {
                    let Some(job) = jobs.get(next.fetch_add(1, Ordering::Relaxed)) else {
                        break;
                    };
                    if let Err(error) = one(plan, job, &ledger) {
                        println!("{}: {error:#}", job.name());
                        stopped.store(true, Ordering::Relaxed);
                    }
                }
            });
        }
    });
    if stopped.load(Ordering::Relaxed) {
        bail!("stopped early; start the same command again to go on");
    }
    report::print(&out)
}

struct Usta {
    group: Group,
    stdin: Option<ChildStdin>,
    launch: Launch,
}

impl Usta {
    fn open(program: &Path, plan: &Plan, job: &Job, repo: &Path, home: &Path) -> Result<Self> {
        fs::create_dir_all(home)?;
        let mut command = Command::new(program);
        command
            .arg("host")
            .arg("--repo")
            .arg(repo)
            .arg("--home")
            .arg(home)
            .arg("--task")
            .arg(&job.task.folder)
            .args(["--model", &plan.model, "--effort", &plan.effort])
            .args(["--trials", &job.variant.trials.join(",")])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(File::create(home.join("host.log"))?);
        let mut group = Group::spawn(&mut command)?;
        let stdin = group.child().stdin.take();
        let stdout = group.child().stdout.take().context("the host is mute")?;
        let mut line = String::new();
        BufReader::new(stdout).read_line(&mut line)?;
        let launch = serde_json::from_str(&line)
            .with_context(|| format!("the host did not start, see {home:?}/host.log"))?;
        Ok(Self {
            group,
            stdin,
            launch,
        })
    }

    fn close(mut self) {
        drop(self.stdin.take());
        let _ = self.group.wait(Duration::from_secs(10));
    }
}

fn one(plan: &Plan, job: &Job, ledger: &Ledger) -> Result<()> {
    let name = format!(
        "{}-{}",
        std::process::id(),
        job.name().replace([' ', '#', ':', '+'], "-")
    );
    let room = yard()?.join(name);
    let repo = room.join("repo");
    let home = room.join("usta");
    let base = start_repository(&job.task.folder, &repo)?;
    let usta = job
        .variant
        .host
        .as_deref()
        .map(|program| Usta::open(program, plan, job, &repo, &home))
        .transpose()?;
    let agent = Agent {
        model: &plan.model,
        effort: &plan.effort,
        budget_usd: job.task.budget_usd,
        with_plugins: plan.with_plugins,
    };
    let launch = usta
        .as_ref()
        .map(|usta| usta.launch.clone())
        .unwrap_or_default();
    let mut command = agent.command(&repo, &job.task.told(), &launch);
    fs::create_dir_all(&job.folder)?;
    let said = job.folder.join("stream.jsonl");
    let number = ledger.spend(&job.name())?;
    println!("{number:>3}  {} started", job.name());
    let started = Instant::now();
    let limit = Duration::from_secs(job.task.minutes * 60);
    let ending = run_into(&mut command, &File::create(&said)?, limit)?;
    let seconds = started.elapsed().as_secs();
    if let Some(usta) = usta {
        usta.close();
    }
    let heard = String::from_utf8_lossy(&fs::read(&said)?).into_owned();
    let told = stream::read(&heard);
    if told.ran_into_a_limit() {
        bail!("the plan has run out: {}", told.reply);
    }
    let verdict = judge(&job.task, &repo, &base, &told.reply, &room)?;
    let _ = git(&repo, &["add", "--all", "--intent-to-add"]);
    let change = git(&repo, &["diff", &base, "--", ".", ":!.claude"]).unwrap_or_default();
    fs::write(job.folder.join(CHANGE), change)?;
    let proofs = home.join("proofs");
    if proofs.is_dir() {
        clone_folder(&proofs, &job.folder.join("proofs"))?;
    }
    let trace = fs::read_to_string(home.join(TRACE)).unwrap_or_default();
    fs::write(job.folder.join(TRACE), &trace)?;
    let outcome = Outcome {
        task: job.task.id.clone(),
        variant: job.variant.name.clone(),
        repeat: job.repeat,
        closed: job.task.closed,
        solved: verdict.solved,
        score: verdict.score,
        peeked: job.task.hard && stream::reaches_for(&heard, &sources()),
        claim: Claim::in_reply(&told.reply),
        timed_out: ending == Ending::TimedOut,
        wrong: verdict.wrong,
        seconds,
        model: plan.model.clone(),
        effort: plan.effort.clone(),
        told,
        watched: Watched::in_trace(&trace),
    };
    let mut file = File::create(job.folder.join(RESULT))?;
    file.write_all(serde_json::to_string_pretty(&outcome)?.as_bytes())?;
    fs::remove_dir_all(&room)?;
    println!(
        "{number:>3}  {} {}{} in {seconds} s for ${:.2}",
        job.name(),
        if outcome.solved {
            "solved"
        } else {
            "NOT solved"
        },
        outcome
            .score
            .map_or_else(String::new, |score| format!(", {score}")),
        outcome.told.cost_usd
    );
    Ok(())
}
