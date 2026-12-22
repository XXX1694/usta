use std::os::unix::process::CommandExt;
use std::process::{Child, Stdio};
use std::thread;
use std::time::{Duration, Instant};

use crate::error::DeviceError;
use crate::loans::kill_group;
use crate::program::Program;

use super::{QUICK, Running, Sdk};

const POLL: Duration = Duration::from_millis(500);
const HEADLESS: [&str; 4] = [
    "-no-window",
    "-no-audio",
    "-no-boot-anim",
    "-no-snapshot-save",
];

impl Sdk {
    pub fn boot(&self, avd: &str, patience: Duration) -> Result<String, DeviceError> {
        if !self.avds()?.iter().any(|known| known == avd) {
            return Err(DeviceError::Refused(format!(
                "there is no Android virtual device named {avd}"
            )));
        }
        let before = self.running()?;
        if let Some(already) = before
            .iter()
            .find(|running| self.runs(&running.serial, avd))
        {
            return Ok(already.serial.clone());
        }
        let begun = Instant::now();
        let mut emulator = started(self.emulator()?, avd)?;
        let leader = emulator.id();
        let booting = self.loans.lend(move || kill_group(leader));
        tracing::info!(avd, "started the Android emulator");
        let serial = self.awaited(&mut emulator, &before, avd, || {
            patience.saturating_sub(begun.elapsed())
        });
        match &serial {
            Ok(serial) => {
                self.started().insert(serial.clone(), leader);
            }
            Err(_) => kill_group(leader),
        }
        drop(booting);
        reaped_later(emulator);
        serial
    }

    fn runs(&self, serial: &str, avd: &str) -> bool {
        self.link(serial)
            .and_then(|link| link.text(&["emu", "avd", "name"], QUICK))
            .is_ok_and(|said| said.lines().next().map(str::trim) == Some(avd))
    }

    fn awaited(
        &self,
        emulator: &mut Child,
        before: &[Running],
        avd: &str,
        patience_left: impl Fn() -> Duration,
    ) -> Result<String, DeviceError> {
        loop {
            if let Some(serial) = self.booted_newcomer(before, avd)? {
                return Ok(serial);
            }
            if let Some(status) = emulator.try_wait()?
                && !status.success()
            {
                return Err(DeviceError::Failed {
                    program: format!("emulator -avd {avd}"),
                    detail: format!("it stopped before the device appeared, {status}"),
                });
            }
            let left = patience_left();
            if left.is_zero() {
                return Err(DeviceError::TimedOut(format!("the emulator {avd}")));
            }
            thread::sleep(POLL.min(left));
        }
    }

    fn booted_newcomer(
        &self,
        before: &[Running],
        avd: &str,
    ) -> Result<Option<String>, DeviceError> {
        let known = |serial: &str| before.iter().any(|running| running.serial == serial);
        Ok(self
            .running()?
            .into_iter()
            .map(|running| running.serial)
            .filter(|serial| !known(serial))
            .find(|serial| self.runs(serial, avd) && self.has_booted(serial)))
    }

    fn has_booted(&self, serial: &str) -> bool {
        self.link(serial)
            .and_then(|link| link.shell(&["getprop", "sys.boot_completed"], QUICK))
            .is_ok_and(|said| said.trim() == "1")
    }
}

fn started(emulator: &Program, avd: &str) -> Result<Child, DeviceError> {
    let mut command = emulator.command(&["-avd", avd]);
    command
        .args(HEADLESS)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .process_group(0);
    Ok(command.spawn()?)
}

fn reaped_later(mut emulator: Child) {
    thread::spawn(move || {
        let _ = emulator.wait();
    });
}
