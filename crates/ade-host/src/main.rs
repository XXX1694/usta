use std::env;
use std::io::Write as _;
use std::path::Path;
use std::process::ExitCode;
use std::time::Duration;

use ade_core::{EventBus, journal};
use ade_host::{Place, READY, Stopped, claim_or_find, run, stop};
use anyhow::{Context as _, bail};
use tracing_subscriber::layer::SubscriberExt as _;
use tracing_subscriber::util::SubscriberInitExt as _;

const IDLE: Duration = Duration::from_secs(60);
const HELP: &str = "usta-host run --data <folder> [--store <file>] [--journal <folder>]\nusta-host stop --data <folder>\nusta-host --version";

fn main() -> ExitCode {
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
        ["run", "--data", folder, more @ ..] => {
            holds(&with(Place::of(Path::new(folder)), more).context(HELP)?)?;
        }
        ["stop", "--data", folder] => ends(&Place::of(Path::new(folder)))?,
        _ => bail!("{HELP}"),
    }
    Ok(())
}

fn with(place: Place, more: &[&str]) -> Option<Place> {
    match more {
        [] => Some(place),
        ["--store", file, more @ ..] => with(place.keeping(Path::new(file)), more),
        ["--journal", folder, more @ ..] => with(place.noting_in(Path::new(folder)), more),
        _ => None,
    }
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

fn notes_down(folder: Option<&Path>) {
    let installed = tracing_subscriber::registry()
        .with(journal::Pen::layer())
        .try_init();
    let begun = folder.map(|folder| {
        journal::begin(
            folder,
            &format!("The host of Usta {} starts", env!("CARGO_PKG_VERSION")),
        )
    });
    if installed.is_err() || begun.is_some_and(|begun| begun.is_err()) {
        eprintln!("the host has no journal");
    }
}

fn holds(place: &Place) -> anyhow::Result<()> {
    let found = claim_or_find(place).context("the folder of the host cannot be locked")?;
    let Some(lock) = found else {
        is_ready();
        return Ok(());
    };
    notes_down(place.journal.as_deref());
    ade_core::ready_to_fork();
    let bus = EventBus::default();
    runtime()?
        .block_on(run(place, Some(lock), bus, IDLE, is_ready))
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
