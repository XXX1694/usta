use std::process::Stdio;
use std::time::Duration;

use ade_core::Program;

use crate::error::DeviceError;
use crate::kept::Kept;
use crate::phones::is_a_serial;

use super::{QUICK, is_emulator};

#[derive(Clone, Debug)]
pub(super) struct Link {
    adb: Program,
    serial: String,
    pub(super) reads_fast: bool,
    pub(super) streams: bool,
    is_a_phone: bool,
}

impl Link {
    pub(super) fn to(adb: &Program, serial: &str) -> Result<Link, DeviceError> {
        if !is_emulator(serial) {
            return Err(DeviceError::Refused(format!(
                "Usta drives emulators only, {serial} is not one"
            )));
        }
        Ok(Link {
            adb: adb.clone(),
            serial: serial.to_owned(),
            reads_fast: false,
            streams: false,
            is_a_phone: false,
        })
    }

    pub(super) fn to_a_phone(adb: &Program, serial: &str) -> Result<Link, DeviceError> {
        if is_emulator(serial) || !is_a_serial(serial) {
            return Err(DeviceError::Refused(format!("{serial} is not a phone")));
        }
        Ok(Link {
            adb: adb.clone(),
            serial: serial.to_owned(),
            reads_fast: false,
            streams: false,
            is_a_phone: true,
        })
    }

    pub(super) fn is_a_phone(&self) -> bool {
        self.is_a_phone
    }

    pub(super) fn reading_slowly(self) -> Self {
        Self {
            reads_fast: false,
            ..self
        }
    }

    pub(super) fn serial(&self) -> &str {
        &self.serial
    }

    pub(super) fn text(&self, args: &[&str], patience: Duration) -> Result<String, DeviceError> {
        Ok(self.adb.text(&self.addressed(args), patience)?)
    }

    pub(super) fn bytes(&self, args: &[&str], patience: Duration) -> Result<Vec<u8>, DeviceError> {
        Ok(self.adb.output(&self.addressed(args), patience)?)
    }

    pub(super) fn shell(&self, words: &[&str], patience: Duration) -> Result<String, DeviceError> {
        let args: Vec<&str> = ["shell"].into_iter().chain(words.iter().copied()).collect();
        self.text(&args, patience)
    }

    pub(super) fn avd_name(&self) -> Option<String> {
        if self.is_a_phone {
            return Some(self.serial.clone());
        }
        let said = self.text(&["emu", "avd", "name"], QUICK).ok()?;
        let name = said.lines().next().map(str::trim)?;
        (!name.is_empty()).then(|| name.to_owned())
    }

    pub(super) fn run(&self, script: &str, patience: Duration) -> Result<(), DeviceError> {
        self.adb
            .fed(&self.addressed(&["shell", "sh"]), script, patience)?;
        Ok(())
    }

    pub(super) fn unwaited(&self, args: &[&str]) -> Result<(), DeviceError> {
        self.adb
            .command(&self.addressed(args))
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()?;
        Ok(())
    }

    pub(super) fn kept(&self, args: &[&str]) -> Result<Kept, DeviceError> {
        Kept::start(self.adb.command(&self.addressed(args)))
    }

    fn addressed<'a>(&'a self, args: &[&'a str]) -> Vec<&'a str> {
        ["-s", self.serial.as_str()]
            .into_iter()
            .chain(args.iter().copied())
            .collect()
    }
}
