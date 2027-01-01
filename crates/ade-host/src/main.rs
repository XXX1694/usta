use std::env;
use std::ffi::OsString;
use std::io::Write as _;
use std::iter;
use std::path::Path;
use std::process::ExitCode;
use std::time::{Duration, SystemTime};

use ade_core::{EventBus, journal};
use ade_host::parent::{RAISED, Watched};
use ade_host::{
    Lamp, Lid, Mac, MacLid, Place, READY, Stopped, claim_or_find, raises, run_feeling,
    stop_for_the_person, watches_with_the_lid,
};
use ade_words::{self as say, Tongue};
use anyhow::{Context as _, bail};
use tracing_subscriber::layer::SubscriberExt as _;
use tracing_subscriber::util::SubscriberInitExt as _;

const WORKS: &str = "work";
const IDLE: Duration = Duration::from_secs(60);
const HELP: &str = "usta-host run --data <folder> [--store <file>] [--journal <folder>]\nusta-host stop --data <folder>\nusta-host --version";

fn tongue_of_the_shell() -> Option<Tongue> {
    let mut known = ["LC_ALL", "LC_MESSAGES", "LANG"].into_iter();
    let told = known.find_map(|name| env::var(name).ok().filter(|value| !value.is_empty()));
    Tongue::of_code(&told?)
}

fn main() -> ExitCode {
    ade_words::speak(tongue_of_the_shell().unwrap_or_default());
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
            let place = with(Place::of(Path::new(folder)), more).context(HELP)?;
            match place.store {
                Some(_) => return watches(&place, &words[1..]),
                None => holds(&place)?,
            }
        }
        [WORKS, "--data", folder, more @ ..] => {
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
        .context(say::host::no_threads())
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
        eprintln!("{}", say::host::no_journal());
    }
}

fn watches(place: &Place, words: &[&str]) -> anyhow::Result<()> {
    let raises = raises(place).context(say::host::no_lock())?;
    let program = env::current_exe()?;
    let words = iter::once(WORKS).chain(words.iter().copied());
    let words: Vec<OsString> = words.map(OsString::from).collect();
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .context(say::host::no_threads())?;
    let mut lid = MacLid;
    let lid = (place.folder.as_path(), &mut lid as &mut dyn Lid);
    let others = || drop(raises);
    let watching = watches_with_the_lid(&program, &words, is_ready, lid, SystemTime::now, others);
    match runtime.block_on(watching)? {
        Watched::LeftInOrder => Ok(()),
        Watched::NeverStood => bail!(say::host::never_stood()),
        Watched::FellTooOften => bail!(say::host::fell_too_often()),
    }
}

fn says_it_was_raised() {
    if let Some(count) = env::var(RAISED)
        .ok()
        .and_then(|falls| falls.parse::<u8>().ok())
    {
        tracing::error!(count, "the host fell and is raised again");
    }
}

fn lamp_of(place: &Place) -> Option<Lamp> {
    let host = env::current_exe().ok()?;
    let store = place.store.as_deref()?;
    cfg!(target_os = "macos")
        .then(|| Lamp::beside(&host, store))
        .flatten()
}

fn holds(place: &Place) -> anyhow::Result<()> {
    let found = claim_or_find(place).context(say::host::no_lock())?;
    let Some(lock) = found else {
        is_ready();
        return Ok(());
    };
    notes_down(place.journal.as_deref());
    says_it_was_raised();
    ade_core::ready_to_fork();
    let bus = EventBus::default();
    let mac = Mac {
        lid: Box::new(MacLid),
        lamp: lamp_of(place),
        ..Mac::itself()
    };
    runtime()?
        .block_on(run_feeling(place, Some(lock), bus, IDLE, is_ready, mac))
        .context(say::host::deaf())
}

fn ends(place: &Place) -> anyhow::Result<()> {
    let said = match runtime()?.block_on(stop_for_the_person(place))? {
        Stopped::NobodyWasThere => say::host::nobody().to_owned(),
        Stopped::Agents(count) => say::host::stopped(count),
        Stopped::ByForce => say::host::by_force().to_owned(),
    };
    println!("{said}");
    Ok(())
}
