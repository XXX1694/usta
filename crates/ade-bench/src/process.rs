use std::fs::File;
use std::io;
use std::os::unix::process::CommandExt as _;
use std::process::{Child, Command, ExitStatus, Stdio};
use std::thread;
use std::time::{Duration, Instant};

use anyhow::{Context as _, Result};

const LOOK: Duration = Duration::from_millis(100);
const GRACE: Duration = Duration::from_secs(5);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ending {
    Exited(Option<i32>),
    TimedOut,
}

pub struct Group(Child);

impl Group {
    pub fn spawn(command: &mut Command) -> Result<Self> {
        let child = command
            .process_group(0)
            .spawn()
            .context("starting a process")?;
        Ok(Self(child))
    }

    pub fn child(&mut self) -> &mut Child {
        &mut self.0
    }

    pub fn wait(&mut self, limit: Duration) -> io::Result<Option<ExitStatus>> {
        let deadline = Instant::now() + limit;
        loop {
            if let Some(status) = self.0.try_wait()? {
                return Ok(Some(status));
            }
            if Instant::now() >= deadline {
                return Ok(None);
            }
            thread::sleep(LOOK);
        }
    }

    fn signal(&self, signal: i32) {
        if let Ok(leader) = i32::try_from(self.0.id())
            && leader > 1
        {
            unsafe {
                libc::killpg(leader, signal);
            }
        }
    }
}

impl Drop for Group {
    fn drop(&mut self) {
        self.signal(libc::SIGTERM);
        if !matches!(self.wait(GRACE), Ok(Some(_))) {
            self.signal(libc::SIGKILL);
        }
        let _ = self.0.wait();
        self.signal(libc::SIGKILL);
    }
}

pub fn run_into(command: &mut Command, said: &File, limit: Duration) -> Result<Ending> {
    command
        .stdin(Stdio::null())
        .stdout(said.try_clone()?)
        .stderr(said.try_clone()?);
    let mut group = Group::spawn(command)?;
    Ok(match group.wait(limit)? {
        Some(status) => Ending::Exited(status.code()),
        None => Ending::TimedOut,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sh(line: &str) -> Command {
        let mut command = Command::new("/bin/sh");
        command.args(["-c", line]);
        command
    }

    #[test]
    fn a_process_that_hangs_is_ended_with_its_children() {
        let folder = tempfile::tempdir().unwrap();
        let said = File::create(folder.path().join("said")).unwrap();
        let mark = folder.path().join("late");
        let line = format!("(sleep 3; touch {}) & sleep 30", mark.display());
        let started = Instant::now();
        let ending = run_into(&mut sh(&line), &said, Duration::from_millis(300)).unwrap();
        assert_eq!(ending, Ending::TimedOut);
        assert!(started.elapsed() < Duration::from_secs(8));
        thread::sleep(Duration::from_secs(4));
        assert!(!mark.exists());
    }

    #[test]
    fn an_exit_code_is_told() {
        let folder = tempfile::tempdir().unwrap();
        let said = File::create(folder.path().join("said")).unwrap();
        let ending = run_into(&mut sh("exit 7"), &said, Duration::from_secs(5)).unwrap();
        assert_eq!(ending, Ending::Exited(Some(7)));
    }
}
