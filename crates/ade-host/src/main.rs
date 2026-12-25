use std::env;
use std::io::Write as _;
use std::path::Path;
use std::process::ExitCode;
use std::time::Duration;

use ade_core::EventBus;
use ade_host::{Place, READY, Stopped, claim_or_find, run, stop};
use anyhow::{Context as _, bail};

const IDLE: Duration = Duration::from_secs(60);
const HELP: &str = "usta-host run --data <folder> [--store <file>]\nusta-host stop --data <folder>\nusta-host --version";

fn main() -> ExitCode {
    tracing_subscriber::fmt()
        .with_writer(std::io::stderr)
        .with_ansi(false)
        .init();
    let words: Vec<String> = env::args().skip(1).collect();
    match does(&words) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("{error:#}");
            ExitCode::FAILURE
        }
    }
}

fn does(words: &[String]) -> anyhow::Result<()> {
    let words: Vec<&str> = words.iter().map(String::as_str).collect();
    match words.as_slice() {
        ["--version"] => println!("usta-host {}", env!("CARGO_PKG_VERSION")),
        ["run", "--data", folder] => holds(&Place::of(Path::new(folder)))?,
        ["run", "--data", folder, "--store", store] => {
            holds(&Place::of(Path::new(folder)).keeping(Path::new(store)))?;
        }
        ["stop", "--data", folder] => ends(&Place::of(Path::new(folder)))?,
        _ => bail!("{HELP}"),
    }
    Ok(())
}

fn runtime() -> anyhow::Result<tokio::runtime::Runtime> {
    tokio::runtime::Builder::new_multi_thread()
        .worker_threads(2)
        .enable_all()
        .build()
        .context("the host has no threads")
}

fn is_ready() {
    let mut out = std::io::stdout();
    let _ = out.write_all(&[READY]).and_then(|()| out.flush());
}

fn holds(place: &Place) -> anyhow::Result<()> {
    let found = claim_or_find(place).context("the folder of the host cannot be locked")?;
    let Some(_lock) = found else {
        is_ready();
        return Ok(());
    };
    runtime()?
        .block_on(run(place, EventBus::default(), IDLE, is_ready))
        .context("the host cannot listen")
}

fn ends(place: &Place) -> anyhow::Result<()> {
    match runtime()?.block_on(stop(place))? {
        Stopped::NobodyWasThere => println!("No agent runs without a window."),
        Stopped::Agents(1) => println!("Stopped 1 terminal."),
        Stopped::Agents(count) => println!("Stopped {count} terminals."),
        Stopped::ByForce => println!("The host did not answer and was ended."),
    }
    Ok(())
}
