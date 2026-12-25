use std::fs;
use std::io;
use std::os::unix::process::CommandExt as _;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::thread;
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};

use crate::bundle::{Info, program_in};
use crate::fault::Fault;
use crate::fetch::forget;
use crate::place::Place;
use crate::proof::Signer;
use crate::running::is_running;
use crate::stage::{Staged, clear};
use crate::swap::exchange;
use crate::tool;

pub const FLAG: &str = "--finish-update";
const OPEN: &str = "/usr/bin/open";
const ARRIVED: &str = "arrived";
const REPLACED: &str = "replaced";
const CAME_BACK: &str = "came-back";
const LOOKS_EVERY: Duration = Duration::from_millis(50);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Opens {
    AsAnApp,
    Plainly,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Plan {
    pub pid: i32,
    pub staged: PathBuf,
    pub place: PathBuf,
    pub code_hash: String,
    pub room: PathBuf,
    pub arguments: Vec<String>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Came {
    pub is_new: bool,
    pub did_not_start: bool,
}

#[derive(Clone, Copy, Debug)]
pub struct Patience {
    pub quits: Duration,
    pub starts: Duration,
}

impl Default for Patience {
    fn default() -> Self {
        Self {
            quits: Duration::from_secs(120),
            starts: Duration::from_secs(60),
        }
    }
}

impl Plan {
    pub fn of(staged: &Staged, room: &Path, arguments: Vec<String>) -> Self {
        Self {
            pid: i32::try_from(std::process::id()).unwrap_or_default(),
            staged: staged.bundle.clone(),
            place: staged.place.clone(),
            code_hash: staged.code_hash.clone(),
            room: room.to_owned(),
            arguments,
        }
    }

    pub fn read(words: &str) -> Option<Self> {
        serde_json::from_str(words).ok()
    }

    pub fn begin(&self, program: &Path) -> io::Result<()> {
        for left in [ARRIVED, REPLACED, CAME_BACK] {
            fs::remove_file(self.room.join(left)).ok();
        }
        let words = serde_json::to_string(self)?;
        let mut command = Command::new(program);
        command.args([FLAG, &words]).process_group(0);
        goes_alone(&mut command)
    }
}

fn goes_alone(command: &mut Command) -> io::Result<()> {
    command
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    let mut child = ade_core::takes_nothing_along(command).spawn()?;
    thread::spawn(move || child.wait());
    Ok(())
}

pub fn finish(plan: &Plan, signer: &Signer, opens: Opens) -> Result<bool, Fault> {
    finish_within(plan, signer, opens, Patience::default())
}

pub fn finish_within(
    plan: &Plan,
    signer: &Signer,
    opens: Opens,
    patience: Patience,
) -> Result<bool, Fault> {
    if !waits(patience.quits, || has_ended(plan.pid)) {
        return Err(Fault::Tool { tool: "quit" });
    }
    let replaced = replace(plan, signer);
    if replaced.is_err() {
        fs::write(plan.room.join(CAME_BACK), "").ok();
    }
    let is_open = open(plan, opens);
    replaced?;
    if is_open && has_arrived(plan, patience.starts) {
        return Ok(true);
    }
    let folder = plan.place.parent().unwrap_or(&plan.place).to_owned();
    exchange(&plan.staged, &plan.place).map_err(|_| Fault::NoRights { folder })?;
    fs::remove_file(plan.room.join(REPLACED)).ok();
    fs::write(plan.room.join(CAME_BACK), "").ok();
    open(plan, opens);
    Ok(false)
}

fn replace(plan: &Plan, signer: &Signer) -> Result<(), Fault> {
    let place = Place::at(&plan.place)?;
    signer.proves_again(&plan.staged, &plan.code_hash)?;
    let (new, old) = (Info::of(&plan.staged)?, Info::of(place.bundle())?);
    if plan.staged != place.beside() || !new.release.is_newer_than(&old.release) {
        return Err(Fault::AnotherVersion);
    }
    exchange(&plan.staged, place.bundle()).map_err(|_| Fault::NoRights {
        folder: place.folder().to_owned(),
    })?;
    fs::write(plan.room.join(REPLACED), "").ok();
    Ok(())
}

fn has_ended(pid: i32) -> bool {
    pid <= 1 || unsafe { libc::kill(pid, 0) } != 0
}

fn waits(patience: Duration, is_over: impl Fn() -> bool) -> bool {
    let until = Instant::now() + patience;
    loop {
        if is_over() {
            return true;
        }
        if Instant::now() >= until {
            return false;
        }
        thread::sleep(LOOKS_EVERY);
    }
}

fn open(plan: &Plan, opens: Opens) -> bool {
    match opens {
        Opens::AsAnApp => {
            let arguments: Vec<&str> = plan.arguments.iter().map(String::as_str).collect();
            let bundle = plan.place.to_string_lossy();
            let mut with = vec!["-n", &bundle, "--args"];
            with.extend(arguments);
            tool::succeeds("open", OPEN, &with, &[]).is_ok()
        }
        Opens::Plainly => {
            let mut command = Command::new(program_in(&plan.place));
            command.args(&plan.arguments).process_group(0);
            goes_alone(&mut command).is_ok()
        }
    }
}

fn has_arrived(plan: &Plan, patience: Duration) -> bool {
    let arrived = plan.room.join(ARRIVED);
    waits(patience, || arrived.exists()) || waits_while_it_runs(plan, &arrived)
}

fn waits_while_it_runs(plan: &Plan, arrived: &Path) -> bool {
    let program = program_in(&plan.place);
    while is_running(&program) {
        if arrived.exists() {
            return true;
        }
        thread::sleep(LOOKS_EVERY);
    }
    arrived.exists()
}

pub fn is_arriving(room: &Path) -> bool {
    room.join(REPLACED).exists()
}

pub fn arrive(room: &Path, place: Option<&Place>) -> Came {
    let took = |name: &str| fs::remove_file(room.join(name)).is_ok();
    let came = Came {
        is_new: took(REPLACED),
        did_not_start: took(CAME_BACK),
    };
    if came.is_new {
        fs::write(room.join(ARRIVED), "").ok();
    }
    if let Some(place) = place {
        clear(&place.beside());
    }
    if came.is_new {
        forget(room);
    }
    came
}
