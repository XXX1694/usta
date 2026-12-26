use std::fs::{self, File};
use std::io::{BufRead as _, BufReader};
use std::path::Path;
use std::process::{ChildStdin, Command, Stdio};
use std::time::{Duration, Instant};

use anyhow::{Context as _, Result, bail};

use crate::claude::{Agent, Launch};
use crate::files::{clone_folder, git, sources, start_repository};
use crate::host::TRACE;
use crate::judge::judge;
use crate::ledger::Ledger;
use crate::limits::{Halt, Limits};
use crate::outcome::{Claim, Outcome, Watched};
use crate::process::{Ending, Group, run_into};
use crate::queue::{Job, Settings, work};
use crate::report;
use crate::room::Room;
use crate::stream;
use crate::task::Task;
use crate::variant::Variant;

pub const RESULT: &str = "result.json";
pub const CHANGE: &str = "change.diff";
const HOST_LOG: &str = "host.log";

#[derive(Clone, Debug)]
pub struct Plan {
    pub tasks: String,
    pub variants: Vec<Variant>,
    pub repeats: u32,
    pub settings: Settings,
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

pub fn run(plan: &Plan) -> Result<()> {
    let settings = settled(&plan.settings)?;
    let tasks = Task::chosen(&plan.tasks)?;
    let mut jobs = Vec::new();
    for repeat in 1..=plan.repeats {
        for task in &tasks {
            for variant in &plan.variants {
                jobs.push(Job::of(&settings.out, task, variant, repeat));
            }
        }
    }
    work(&settings, jobs)?;
    if settings.dry {
        return Ok(());
    }
    report::print(&settings.out)
}

pub fn settled(settings: &Settings) -> Result<Settings> {
    fs::create_dir_all(&settings.out)?;
    Ok(Settings {
        out: settings.out.canonicalize()?,
        ..settings.clone()
    })
}

struct Usta {
    group: Group,
    stdin: Option<ChildStdin>,
    launch: Launch,
}

impl Usta {
    fn open(program: &Path, plan: &Settings, job: &Job, repo: &Path, home: &Path) -> Result<Self> {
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
            .stderr(File::create(home.join(HOST_LOG))?);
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

pub fn one(settings: &Settings, job: &Job, ledger: &Ledger, limits: &Limits) -> Result<String> {
    let room = Room::named(&job.name().replace([' ', '#', ':', '+'], "-"))?;
    let ran = in_room(settings, job, ledger, limits, room.path());
    let log = room.path().join("usta").join(HOST_LOG);
    if ran.is_err() && log.is_file() {
        fs::create_dir_all(&job.folder)?;
        fs::copy(log, job.folder.join(HOST_LOG))?;
    }
    ran
}

fn in_room(
    settings: &Settings,
    job: &Job,
    ledger: &Ledger,
    limits: &Limits,
    room: &Path,
) -> Result<String> {
    let repo = room.join("repo");
    let home = room.join("usta");
    let base = start_repository(&job.task.folder, &repo)?;
    let usta = job
        .variant
        .host
        .as_deref()
        .map(|program| Usta::open(program, settings, job, &repo, &home))
        .transpose()?;
    let agent = Agent {
        model: &settings.model,
        effort: &settings.effort,
        budget_usd: job.task.budget_usd,
        with_plugins: settings.with_plugins,
    };
    let launch = usta
        .as_ref()
        .map(|usta| usta.launch.clone())
        .unwrap_or_default();
    let mut command = agent.command(&repo, &job.task.told(), &launch);
    let passing = room.join("tmp");
    fs::create_dir_all(&passing)?;
    command.env("TMPDIR", &passing);
    fs::create_dir_all(&job.folder)?;
    let said = job.folder.join("stream.jsonl");
    let number = ledger.spend(&job.name(), job.task.runs())?;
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
    limits.heard(told.plan_used);
    if told.ran_into_a_limit() {
        bail!(Halt(format!("the plan has run out: {}", told.reply)));
    }
    let timed_out = ending == Ending::TimedOut;
    if !timed_out && told.broke_off() {
        bail!("claude broke off: {} {}", told.subtype, told.reply);
    }
    let verdict = judge(&job.task, &repo, &base, &told.reply, room)?;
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
        parts: verdict.parts,
        peeked: job.task.hard && stream::reaches_for(&heard, &sources()),
        claim: Claim::in_reply(&told.reply),
        timed_out,
        wrong: verdict.wrong,
        seconds,
        model: settings.model.clone(),
        effort: settings.effort.clone(),
        told,
        watched: Watched::in_trace(&trace),
    };
    let draft = job.folder.join("result.draft");
    fs::write(&draft, serde_json::to_string_pretty(&outcome)?)?;
    fs::rename(&draft, job.folder.join(RESULT))?;
    Ok(format!("{number:>3}  {} {}", job.name(), summary(&outcome)))
}

fn summary(outcome: &Outcome) -> String {
    let solved = if outcome.solved {
        "solved"
    } else {
        "NOT solved"
    };
    let score = outcome
        .score
        .map_or_else(String::new, |score| format!(", {score}"));
    let plan = outcome
        .told
        .plan_used
        .map_or_else(String::new, |used| format!(", plan {:.0} %", used * 100.0));
    format!(
        "{solved}{score} in {} s for ${:.2}{plan}",
        outcome.seconds, outcome.told.cost_usd
    )
}
