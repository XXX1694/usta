use std::io::Read;
use std::process::Stdio;
use std::thread;
use std::time::{Duration, Instant};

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
    let printed = drained(child.stdout.take());
    let complained = drained(child.stderr.take());
    let deadline = Instant::now() + patience;
    while child.try_wait().ok()?.is_none() {
        if Instant::now() >= deadline {
            let _ = child.kill();
            let _ = child.wait();
            return None;
        }
        thread::sleep(POLL);
    }
    let mut said = printed.join().unwrap_or_default();
    said.push_str(&complained.join().unwrap_or_default());
    Some(said)
}

fn drained<R: Read + Send + 'static>(pipe: Option<R>) -> thread::JoinHandle<String> {
    thread::spawn(move || {
        let mut bytes = Vec::new();
        if let Some(mut pipe) = pipe {
            let _ = pipe.read_to_end(&mut bytes);
        }
        String::from_utf8_lossy(&bytes).into_owned()
    })
}
