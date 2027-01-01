use std::path::Path;
use std::process::{Command, Stdio};
use std::thread;
use std::time::{Duration, Instant};

use crate::bundle::program_in;
use crate::fault::Fault;
use crate::hold::Hold;
use crate::stage::Staged;

pub const BEGINS: &str = "--begins";
const TOOL: &str = "begin";
const PATIENCE: Duration = Duration::from_secs(60);
const LOOKS_EVERY: Duration = Duration::from_millis(50);

impl Staged {
    pub fn begins(&self) -> Result<(), Fault> {
        begins(&self.bundle, PATIENCE)
    }
}

pub(crate) fn begins(bundle: &Path, patience: Duration) -> Result<(), Fault> {
    let _held = Hold::on(&[bundle]);
    let mut command = Command::new(program_in(bundle));
    command
        .arg(BEGINS)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    let begun = ade_core::takes_nothing_along(&mut command).spawn();
    let mut child = begun.map_err(|_| Fault::DoesNotBegin)?;
    let until = Instant::now() + patience;
    while Instant::now() < until {
        match child.try_wait() {
            Ok(None) => thread::sleep(LOOKS_EVERY),
            Ok(Some(status)) if status.success() => return Ok(()),
            _ => return Err(Fault::DoesNotBegin),
        }
    }
    child.kill().ok();
    child.wait().ok();
    Err(Fault::Tool { tool: TOOL })
}
