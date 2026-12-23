use std::path::PathBuf;

use anyhow::{Context as _, Result, bail};

use crate::host::Hosted;
use crate::runner::Plan;
use crate::variant::Variant;

pub const HELP: &str = "\
ade-bench measures how the harness of Usta helps Claude Code.

  ade-bench list
  ade-bench prove [task,...]
  ade-bench run --out <folder> [--tasks open|closed|hard|hard-closed|all|id,...] [--repeat 2]
                [--variants bare,before,after,after:<trial>+<trial>]
                [--before <ade-bench built from the old commit>]
                [--model opus] [--effort high] [--parallel 3] [--with-plugins]
  ade-bench report <folder>
  ade-bench again <folder>            judge finished runs again after a check was put right
  ade-bench hooks [guard]           how long a hook holds the agent
  ade-bench told <folder> <check>   what the agent hears of a check that fails
  ade-bench soak [seconds] [agents] whether memory, files or threads grow

`run` skips what the folder already holds, so an interrupted run goes on.
";

const MODEL: &str = "opus";
const EFFORT: &str = "high";
const REPEATS: u32 = 2;
const PARALLEL: usize = 3;
const GUARD: &str = "guard";
const SOAK_SECONDS: u64 = 60;
const SOAK_AGENTS: u64 = 15;
const MOST_AT_ONCE: usize = 3;

#[derive(Debug)]
pub enum Command {
    List,
    Prove { tasks: Vec<String> },
    Run(Plan),
    Report { folder: PathBuf },
    Hooks { guard: String },
    Soak { seconds: u64, agents: usize },
    Again { folder: PathBuf },
    Told { folder: PathBuf, command: String },
    Host(Hosted),
    Tools { home: PathBuf, session: String },
    Help,
}

struct Words<I>(I);

impl<I: Iterator<Item = String>> Words<I> {
    fn value(&mut self, flag: &str) -> Result<String> {
        self.0
            .next()
            .with_context(|| format!("{flag} needs a value"))
    }

    fn number(&mut self, usual: u64) -> Result<u64> {
        self.0.next().map_or(Ok(usual), |text| Ok(text.parse()?))
    }
}

pub fn parse(words: impl Iterator<Item = String>) -> Result<Command> {
    let mut words = Words(words);
    let Some(first) = words.0.next() else {
        return Ok(Command::Help);
    };
    match first.as_str() {
        "list" => Ok(Command::List),
        "prove" => Ok(Command::Prove {
            tasks: words.0.next().map(|text| listed(&text)).unwrap_or_default(),
        }),
        "run" => run(words).map(Command::Run),
        "report" => Ok(Command::Report {
            folder: words.value("report")?.into(),
        }),
        "hooks" => Ok(Command::Hooks {
            guard: words.0.next().unwrap_or_else(|| GUARD.to_owned()),
        }),
        "soak" => Ok(Command::Soak {
            seconds: words.number(SOAK_SECONDS)?,
            agents: usize::try_from(words.number(SOAK_AGENTS)?)?,
        }),
        "again" => Ok(Command::Again {
            folder: words.value("again")?.into(),
        }),
        "told" => Ok(Command::Told {
            folder: words.value("told")?.into(),
            command: words.value("told")?,
        }),
        "host" => host(words).map(Command::Host),
        ade_mcp::PROXY_FLAG => tools(words),
        "help" | "--help" | "-h" => Ok(Command::Help),
        other => bail!("unknown command {other}\n\n{HELP}"),
    }
}

fn run(mut words: Words<impl Iterator<Item = String>>) -> Result<Plan> {
    let mut out = None;
    let mut before = None;
    let mut variants = "bare,before,after".to_owned();
    let mut plan = Plan {
        out: PathBuf::new(),
        tasks: "open".to_owned(),
        variants: Vec::new(),
        repeats: REPEATS,
        model: MODEL.to_owned(),
        effort: EFFORT.to_owned(),
        parallel: PARALLEL,
        with_plugins: false,
    };
    while let Some(flag) = words.0.next() {
        match flag.as_str() {
            "--out" => out = Some(PathBuf::from(words.value(&flag)?)),
            "--before" => before = Some(PathBuf::from(words.value(&flag)?)),
            "--variants" => variants = words.value(&flag)?,
            "--tasks" => plan.tasks = words.value(&flag)?,
            "--repeat" => plan.repeats = words.value(&flag)?.parse()?,
            "--model" => plan.model = words.value(&flag)?,
            "--effort" => plan.effort = words.value(&flag)?,
            "--parallel" => plan.parallel = words.value(&flag)?.parse()?,
            "--with-plugins" => plan.with_plugins = true,
            other => bail!("unknown option {other}\n\n{HELP}"),
        }
    }
    plan.out = out.context("run needs --out <folder>")?;
    plan.parallel = plan.parallel.clamp(1, MOST_AT_ONCE);
    plan.variants = listed(&variants)
        .iter()
        .map(|name| Variant::named(name, before.as_deref()))
        .collect::<Result<_>>()?;
    Ok(plan)
}

fn host(mut words: Words<impl Iterator<Item = String>>) -> Result<Hosted> {
    let mut hosted = Hosted::default();
    while let Some(flag) = words.0.next() {
        match flag.as_str() {
            "--repo" => hosted.repo = words.value(&flag)?.into(),
            "--home" => hosted.home = words.value(&flag)?.into(),
            "--task" => hosted.task = words.value(&flag)?.into(),
            "--model" => hosted.model = words.value(&flag)?,
            "--effort" => hosted.effort = words.value(&flag)?,
            "--trials" => hosted.trials = listed(&words.value(&flag)?),
            other => bail!("unknown option {other}"),
        }
    }
    Ok(hosted)
}

fn tools(mut words: Words<impl Iterator<Item = String>>) -> Result<Command> {
    let mut home = None;
    let mut session = None;
    while let Some(flag) = words.0.next() {
        match flag.as_str() {
            ade_mcp::HOME_FLAG => home = Some(PathBuf::from(words.value(&flag)?)),
            ade_mcp::SESSION_FLAG => session = Some(words.value(&flag)?),
            other => bail!("unknown option {other}"),
        }
    }
    Ok(Command::Tools {
        home: home.context("--home is missing")?,
        session: session.context("--session is missing")?,
    })
}

pub fn listed(text: &str) -> Vec<String> {
    text.split(',')
        .map(str::trim)
        .filter(|word| !word.is_empty())
        .map(str::to_owned)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parsed(line: &str) -> Result<Command> {
        parse(line.split_whitespace().map(str::to_owned))
    }

    #[test]
    fn a_run_names_its_variants_and_keeps_to_three_at_once() {
        let line = "run --out /tmp/x --before /old/bench --variants bare,before --parallel 9";
        let Ok(Command::Run(plan)) = parsed(line) else {
            panic!("not a run");
        };
        assert_eq!(plan.parallel, 3);
        assert_eq!(plan.repeats, 2);
        let names: Vec<_> = plan.variants.iter().map(|it| it.name.as_str()).collect();
        assert_eq!(names, ["bare", "before"]);
    }

    #[test]
    fn what_is_missing_or_unknown_is_said() {
        assert!(parsed("run --variants bare").is_err());
        assert!(parsed("run --out /tmp/x --variants before").is_err());
        assert!(parsed("run --out /tmp/x --fast").is_err());
        assert!(parsed("fly").is_err());
        assert!(matches!(parsed(""), Ok(Command::Help)));
    }
}
