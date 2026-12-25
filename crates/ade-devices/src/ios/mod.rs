mod boots;
mod camera;
#[cfg(target_os = "macos")]
mod clipboard;
mod device;
mod devices;
mod eyes;
mod glimpse;
mod hollow;
mod in_use;
mod input;
#[cfg(target_os = "macos")]
mod keyboard;
#[cfg(target_os = "macos")]
mod live;
mod memory;
mod panel;
mod probe;
mod settings;
mod shape;
mod tidy;
mod ui;
mod watchdog;
mod web_page;

use std::env;
#[cfg(target_os = "macos")]
use std::path::Path;
use std::process::Stdio;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use ade_core::{Leash, Program, find_program};

use crate::error::DeviceError;
use crate::loans::{Loan, Loans};

pub use boots::Boots;
pub use device::IosDevice;
pub use devices::{Simulator, parse_devices};
pub use ui::parse_ui;

use devices::boot_of;
#[cfg(target_os = "macos")]
use devices::power_of;
use in_use::is_in_use;
use watchdog::Watchdog;

const PICTURE: Duration = Duration::from_secs(8);
const QUICK: Duration = Duration::from_secs(15);
const SLOW: Duration = Duration::from_secs(30);
const LONGEST_BOOT: Duration = Duration::from_secs(3600);
#[cfg(target_os = "macos")]
const SHELL: &str = "/bin/sh";
#[cfg(target_os = "macos")]
const CLIPBOARD_THEN_SHUT_DOWN: &str =
    r#"udid="$1"; shift; "$@" pbcopy "$udid"; exec "$@" shutdown "$udid""#;
const PROCESSES: &str = "/bin/ps";
const XCRUN_HINT: &str = "xcode-select --install";
pub const AXE_HINT: &str = "brew install cameroncooke/axe/axe";
pub const SCREEN_FLAG: &str = "--simulator-screen";

pub fn serve_screen(udid: &str, port: &str) -> Result<(), DeviceError> {
    #[cfg(target_os = "macos")]
    return live::serve(udid, port).map_err(DeviceError::Refused);
    #[cfg(not(target_os = "macos"))]
    return Err(DeviceError::Refused(format!(
        "no simulator {udid} for {port}: simulators run on a Mac only"
    )));
}

#[derive(Clone, Debug)]
pub struct Simctl {
    simctl: Program,
    axe: Option<Program>,
    screen: Option<Program>,
    keeps_axe: bool,
    boots: Boots,
    under_way: Leash,
    loans: Loans,
    processes: Program,
    #[cfg(target_os = "macos")]
    drawers: clipboard::Drawers,
}

impl Simctl {
    pub fn locate() -> Result<Simctl, DeviceError> {
        let xcrun =
            find_program("xcrun", &[]).ok_or_else(|| DeviceError::missing("xcrun", XCRUN_HINT))?;
        let axe = find_program("axe", &[]).map(Program::at);
        let found = Simctl::with(Program::at(xcrun).with(&["simctl"]), axe);
        let usta = Program::at(env::current_exe()?).with(&[SCREEN_FLAG]);
        Ok(found.screened_by(usta).keeping_axe())
    }

    pub fn with(simctl: Program, axe: Option<Program>) -> Simctl {
        Simctl {
            simctl,
            axe,
            screen: None,
            keeps_axe: false,
            boots: Boots::default(),
            under_way: Leash::default(),
            loans: Loans::default(),
            processes: Program::at(PROCESSES),
            #[cfg(target_os = "macos")]
            drawers: clipboard::Drawers::default(),
        }
    }

    pub fn screened_by(mut self, helper: Program) -> Simctl {
        self.screen = Some(helper);
        self
    }

    #[must_use]
    pub fn noting(mut self, boots: Boots) -> Simctl {
        self.boots = boots;
        self
    }

    #[must_use]
    pub fn lending(mut self, loans: Loans) -> Simctl {
        self.loans = loans;
        self
    }

    #[must_use]
    pub fn seeing_processes_by(mut self, processes: Program) -> Simctl {
        self.processes = processes;
        self
    }

    #[must_use]
    pub fn keeping_axe(mut self) -> Simctl {
        self.keeps_axe = true;
        self
    }

    pub fn has_axe(&self) -> bool {
        self.axe.is_some()
    }

    pub fn simulators(&self) -> Result<Vec<Simulator>, DeviceError> {
        parse_devices(&self.simctl.text(&["list", "devices", "--json"], QUICK)?)
    }

    pub fn boot(&self, udid: &str, patience: Duration) -> Result<Option<Loan>, DeviceError> {
        let is_theirs = Arc::new(AtomicBool::new(false));
        let watchdog = Arc::new(Watchdog::over(&self.simctl, udid));
        let loan = self.loans.lend({
            let (simctl, udid) = (self.clone(), udid.to_owned());
            let (is_theirs, watchdog) = (Arc::clone(&is_theirs), Arc::clone(&watchdog));
            move || {
                if is_theirs.load(Ordering::SeqCst) {
                    simctl.under_way.cut();
                } else if simctl.shut_down_unwaited(&udid).is_ok() {
                    watchdog.leaves();
                }
            }
        });
        let patience = patience.min(LONGEST_BOOT);
        let begun = Instant::now();
        let booted = self.wait_for(&["boot", udid], patience);
        let is_ours = !matches!(booted, Err(DeviceError::Failed { .. }));
        is_theirs.store(!is_ours, Ordering::SeqCst);
        if !is_ours {
            watchdog.leaves();
        }
        let ready = settled(booted, &["booted", "booting"]).and_then(|()| {
            if is_ours {
                self.note(udid);
            }
            let left = patience.saturating_sub(begun.elapsed());
            self.wait_for(&["bootstatus", udid], left)
        });
        if is_ours && ready.is_err() {
            let _ = self.shut_down(udid);
        }
        ready?;
        if is_ours {
            self.note(udid);
        }
        Ok(is_ours.then_some(loan))
    }

    fn wait_for(&self, words: &[&str], patience: Duration) -> Result<String, DeviceError> {
        Ok(self.simctl.text_on(&self.under_way, words, patience)?)
    }

    fn note(&self, udid: &str) {
        if !self.boots.are_noted() {
            return;
        }
        match self.booted_at(udid) {
            Ok(Some(booted_at)) => self.boots.began(udid, booted_at),
            Ok(None) => {}
            Err(error) => tracing::warn!(%error, "the time of a boot is unknown"),
        }
    }

    fn booted_at(&self, udid: &str) -> Result<Option<String>, DeviceError> {
        let listed = self.simctl.text(&["list", "devices", "--json"], QUICK)?;
        boot_of(&listed, udid)
    }

    pub fn end_what_was_left_on(&self) {
        self.boots.look_back_once(|noted| {
            for (udid, noted_at) in noted {
                match self.booted_at(&udid) {
                    Ok(Some(booted_at)) if booted_at == noted_at && self.is_in_use(&udid) => {
                        tracing::warn!(udid, "a simulator that Usta booted is in use, it stays on");
                        self.boots.ended(&udid);
                    }
                    Ok(Some(booted_at)) if booted_at == noted_at => {
                        tracing::info!(udid, "Usta left this simulator on, shutting it down");
                        if let Err(error) = self.shut_down(&udid) {
                            tracing::warn!(%error, "a simulator from the last time stays on");
                        }
                    }
                    Ok(_) => self.boots.ended(&udid),
                    Err(error) => tracing::warn!(%error, "simulators could not be looked at"),
                }
            }
        });
    }

    fn is_in_use(&self, udid: &str) -> bool {
        let running = self.processes.text(&["-axww", "-o", "command="], QUICK);
        running.map_or(true, |commands| is_in_use(&commands, udid))
    }

    pub fn shut_down(&self, udid: &str) -> Result<(), DeviceError> {
        let asked = self.simctl.text(&["shutdown", udid], SLOW);
        settled(asked.map_err(DeviceError::from), &["shutdown"])?;
        self.boots.ended(udid);
        Ok(())
    }

    pub fn shut_down_unwaited(&self, udid: &str) -> Result<(), DeviceError> {
        self.under_way.cut();
        #[cfg(target_os = "macos")]
        if let Some(text) = self.drawers.take(udid) {
            let shell = Path::new(SHELL);
            let both = self
                .simctl
                .through(shell, CLIPBOARD_THEN_SHUT_DOWN, &[udid]);
            return Ok(both.fed_unwaited(&[], &text)?);
        }
        self.simctl
            .command(&["shutdown", udid])
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()?;
        Ok(())
    }

    #[cfg(target_os = "macos")]
    fn clipboard_of(&self, udid: &str) -> clipboard::Clipboard {
        clipboard::Clipboard::of(self.simctl.clone(), udid).kept_in(&self.drawers, &self.loans)
    }

    #[cfg(target_os = "macos")]
    fn device(&self, udid: &str, clipboard: clipboard::Clipboard) -> IosDevice {
        IosDevice::over(self.clone(), udid.to_owned()).sharing(clipboard)
    }

    pub fn attach(&self, udid: &str) -> Result<IosDevice, DeviceError> {
        let known = self
            .simulators()?
            .into_iter()
            .find(|simulator| simulator.udid.eq_ignore_ascii_case(udid.trim()))
            .ok_or_else(|| DeviceError::Refused(format!("there is no simulator {udid}")))?;
        Ok(IosDevice::over(self.clone(), known.udid))
    }
}

fn settled(answer: Result<String, DeviceError>, states: &[&str]) -> Result<(), DeviceError> {
    match answer {
        Err(DeviceError::Failed { detail, .. })
            if states.iter().any(|state| is_already(&detail, state)) =>
        {
            Ok(())
        }
        other => other.map(drop),
    }
}

fn is_already(detail: &str, state: &str) -> bool {
    let detail = detail.to_ascii_lowercase();
    detail.contains(&format!("current state: {state}"))
        || detail.contains(&format!("already {state}"))
}
