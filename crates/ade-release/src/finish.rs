use std::io;
use std::os::unix::process::CommandExt as _;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::thread;
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};

use crate::arrival::{self, Arrival, goes_in_place, has_arrived, is_taken_back};
use crate::back::{self, Back};
use crate::bundle::{Info, program_in};
use crate::fault::Fault;
use crate::hold::{Hold, alone_with};
use crate::place::Place;
use crate::proof::Signer;
use crate::running::is_running;
use crate::stage::Staged;
use crate::swap::exchange;
use crate::tool;

pub const FLAG: &str = "--finish-update";
const OPEN: &str = "/usr/bin/open";
const LOOKS_EVERY: Duration = Duration::from_millis(50);
const WATCHES_EVERY: Duration = Duration::from_millis(250);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Opens {
    AsAnApp,
    Plainly,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Errand {
    Restarts,
    Leaves,
    LooksAfter,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Plan {
    pub errand: Errand,
    pub pid: i32,
    pub staged: PathBuf,
    pub place: PathBuf,
    pub code_hash: String,
    pub room: PathBuf,
    pub lock: PathBuf,
    pub arguments: Vec<String>,
}

#[derive(Clone, Copy, Debug)]
pub struct Patience {
    pub quits: Duration,
    pub lets_go: Duration,
    pub starts: Duration,
}

impl Default for Patience {
    fn default() -> Self {
        Self {
            quits: Duration::from_secs(120),
            lets_go: Duration::from_secs(10),
            starts: Duration::from_secs(60),
        }
    }
}

impl Plan {
    pub fn of(
        staged: &Staged,
        errand: Errand,
        room: &Path,
        lock: &Path,
        arguments: Vec<String>,
    ) -> Self {
        Self {
            errand,
            pid: own_pid(),
            staged: staged.bundle.clone(),
            place: staged.place.clone(),
            code_hash: staged.code_hash.clone(),
            room: room.to_owned(),
            lock: lock.to_owned(),
            arguments,
        }
    }

    pub fn looks_after(new: &Arrival, lock: &Path, arguments: Vec<String>) -> Self {
        Self {
            errand: Errand::LooksAfter,
            pid: own_pid(),
            staged: new.place.beside(),
            place: new.place.bundle().to_owned(),
            code_hash: String::new(),
            room: new.room.clone(),
            lock: lock.to_owned(),
            arguments,
        }
    }

    pub fn read(words: &str) -> Option<Self> {
        serde_json::from_str(words).ok()
    }

    pub fn begin(&self, program: &Path) -> io::Result<()> {
        if self.errand != Errand::LooksAfter {
            arrival::forget_the_last(&self.room);
            back::forget_the_last(&self.room);
        }
        let words = serde_json::to_string(self)?;
        let mut command = Command::new(program);
        command.args([FLAG, &words]).process_group(0);
        goes_alone(&mut command)
    }

    fn folder(&self) -> PathBuf {
        self.place.parent().unwrap_or(&self.place).to_owned()
    }
}

fn own_pid() -> i32 {
    i32::try_from(std::process::id()).unwrap_or_default()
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
    let held = Hold::on(&[&plan.staged, &plan.place]);
    if plan.errand == Errand::LooksAfter {
        return looks_after(plan, signer, opens, patience);
    }
    if !waits(patience.quits, || has_ended(plan.pid)) {
        return Err(Fault::Tool { tool: "quit" });
    }
    let Some(alone) = alone_with(&plan.lock, patience.lets_go) else {
        return Err(Fault::Taken {
            folder: plan.folder(),
        });
    };
    let replaced = replace(plan, signer);
    if let Err(fault) = &replaced {
        Back::Refused(fault.clone()).tells(&plan.room);
    }
    if plan.errand == Errand::Leaves {
        drop(held);
        return replaced.map(|_| true);
    }
    drop(alone);
    let is_open = open(plan, opens);
    let old = replaced?;
    if is_open && lives(plan, patience.starts) {
        return Ok(true);
    }
    gives_back(plan, &old, signer, opens, patience)
}

fn looks_after(
    plan: &Plan,
    signer: &Signer,
    opens: Opens,
    patience: Patience,
) -> Result<bool, Fault> {
    let (old, new) = (Info::of(&plan.staged)?, Info::of(&plan.place)?);
    if !new.release.is_newer_than(&old.release) {
        return Err(Fault::AnotherVersion);
    }
    let old = signer.knows(&plan.staged)?;
    while !has_arrived(&plan.room) {
        let is_over = has_ended(plan.pid);
        thread::sleep(WATCHES_EVERY);
        if is_over && !has_arrived(&plan.room) {
            return gives_back(plan, &old, signer, opens, patience);
        }
    }
    Ok(true)
}

fn gives_back(
    plan: &Plan,
    old: &str,
    signer: &Signer,
    opens: Opens,
    patience: Patience,
) -> Result<bool, Fault> {
    let Some(alone) = alone_with(&plan.lock, patience.lets_go) else {
        return Ok(true);
    };
    signer.proves_again(&plan.staged, old)?;
    exchanged(plan)?;
    is_taken_back(&plan.room);
    Back::DidNotStart.tells(&plan.room);
    drop(alone);
    open(plan, opens);
    Ok(false)
}

fn replace(plan: &Plan, signer: &Signer) -> Result<String, Fault> {
    let place = Place::at(&plan.place)?;
    signer.proves_again(&plan.staged, &plan.code_hash)?;
    let (new, old) = (Info::of(&plan.staged)?, Info::of(place.bundle())?);
    if plan.staged != place.beside() || !new.release.is_newer_than(&old.release) {
        return Err(Fault::AnotherVersion);
    }
    let old = signer.knows(place.bundle())?;
    goes_in_place(&plan.room, &new.release).map_err(|_| Fault::NoRights {
        folder: plan.room.clone(),
    })?;
    let exchanged = exchanged(plan);
    if exchanged.is_err() {
        is_taken_back(&plan.room);
    }
    exchanged.map(|()| old)
}

fn exchanged(plan: &Plan) -> Result<(), Fault> {
    let folder = plan.folder();
    exchange(&plan.staged, &plan.place).map_err(|error| match error.kind() {
        io::ErrorKind::PermissionDenied => Fault::Forbidden { folder },
        _ => Fault::Tool { tool: "exchange" },
    })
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

fn lives(plan: &Plan, patience: Duration) -> bool {
    let program = program_in(&plan.place);
    let until = Instant::now() + patience;
    let mut was_seen = false;
    loop {
        if has_arrived(&plan.room) {
            return true;
        }
        let runs = is_running(&program);
        was_seen |= runs;
        if !runs && (was_seen || Instant::now() >= until) {
            thread::sleep(WATCHES_EVERY);
            return has_arrived(&plan.room);
        }
        thread::sleep(WATCHES_EVERY);
    }
}
