use std::process::Stdio;
use std::time::{Duration, Instant};

use ade_core::ChildOutput;

use crate::program::Program;

use super::QUICK;

const POLL: Duration = Duration::from_millis(20);
const STDOUT_NOTE: &str = "\"-\" for stdout";

pub(super) fn screenshot_reaches_stdout(simctl: &Program) -> bool {
    everything_said(simctl, &["help", "io"], QUICK).is_some_and(|help| help.contains(STDOUT_NOTE))
}

fn everything_said(program: &Program, args: &[&str], patience: Duration) -> Option<String> {
    let mut child = program
        .command(args)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .ok()?;
    let mut heard = ChildOutput::of(&mut child);
    let deadline = Instant::now() + patience;
    while child.try_wait().ok()?.is_none() {
        if Instant::now() >= deadline {
            let _ = child.kill();
            let _ = child.wait();
            return None;
        }
        heard.listen(POLL);
    }
    let (printed, complained) = heard.rest();
    let said = [printed, complained].concat();
    Some(String::from_utf8_lossy(&said).into_owned())
}
