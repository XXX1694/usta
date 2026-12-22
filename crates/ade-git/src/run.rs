use std::io::{Read, Write};
use std::path::Path;
use std::process::{Command, Output, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;
use std::time::{Duration, Instant};

use crate::error::GitError;

static ISOLATED: AtomicBool = AtomicBool::new(false);

const ISOLATED_CONFIG: [(&str, &str); 6] = [
    ("user.name", "Usta"),
    ("user.email", "usta@example.invalid"),
    ("init.defaultBranch", "main"),
    ("commit.gpgsign", "false"),
    ("core.excludesFile", "/dev/null"),
    ("core.attributesFile", "/dev/null"),
];

const REPOSITORY_OVERRIDES: [&str; 8] = [
    "GIT_DIR",
    "GIT_WORK_TREE",
    "GIT_INDEX_FILE",
    "GIT_OBJECT_DIRECTORY",
    "GIT_ALTERNATE_OBJECT_DIRECTORIES",
    "GIT_COMMON_DIR",
    "GIT_NAMESPACE",
    "GIT_PREFIX",
];

const POLL: Duration = Duration::from_millis(40);

pub fn isolate() {
    ISOLATED.store(true, Ordering::SeqCst);
}

pub(crate) fn isolated() -> bool {
    ISOLATED.load(Ordering::SeqCst)
}

pub(crate) struct Git<'a> {
    dir: &'a Path,
    literal: bool,
}

impl<'a> Git<'a> {
    pub(crate) fn at(dir: &'a Path) -> Self {
        Git {
            dir,
            literal: false,
        }
    }

    pub(crate) fn literal(mut self) -> Self {
        self.literal = true;
        self
    }

    pub(crate) fn output(&self, args: &[&str]) -> Result<Output, GitError> {
        Ok(self.command(args).output()?)
    }

    pub(crate) fn run(&self, args: &[&str]) -> Result<Vec<u8>, GitError> {
        let output = self.output(args)?;
        if output.status.success() {
            Ok(output.stdout)
        } else {
            Err(failure(args, &output))
        }
    }

    pub(crate) fn feed(&self, args: &[&str], input: &[u8]) -> Result<bool, GitError> {
        let mut child = self
            .command(args)
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()?;
        if let Some(mut pipe) = child.stdin.take() {
            pipe.write_all(input)?;
        }
        Ok(child.wait()?.success())
    }

    pub(crate) fn text(&self, args: &[&str]) -> Result<String, GitError> {
        Ok(String::from_utf8_lossy(&self.run(args)?).trim().to_owned())
    }

    pub(crate) fn succeeds(&self, args: &[&str]) -> Result<bool, GitError> {
        let output = self.output(args)?;
        match output.status.code() {
            Some(0) => Ok(true),
            Some(1) => Ok(false),
            _ => Err(failure(args, &output)),
        }
    }

    pub(crate) fn differences(&self, args: &[&str]) -> Result<Vec<u8>, GitError> {
        let output = self.output(args)?;
        match output.status.code() {
            Some(0 | 1) => Ok(output.stdout),
            _ => Err(failure(args, &output)),
        }
    }

    pub(crate) fn finishes_within(&self, args: &[&str], limit: Duration) -> Result<bool, GitError> {
        let mut child = self
            .command(args)
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()?;
        let deadline = Instant::now() + limit;
        loop {
            if let Some(status) = child.try_wait()? {
                return Ok(status.success());
            }
            if Instant::now() >= deadline {
                child.kill()?;
                child.wait()?;
                return Err(GitError::TimedOut(args.join(" ")));
            }
            thread::sleep(POLL);
        }
    }

    pub(crate) fn runs_within(&self, args: &[&str], limit: Duration) -> Result<(), GitError> {
        let mut child = self
            .command(args)
            .stdout(Stdio::null())
            .stderr(Stdio::piped())
            .spawn()?;
        let complaints = child.stderr.take();
        let reader = thread::spawn(move || {
            let mut text = Vec::new();
            if let Some(mut complaints) = complaints {
                let _ = complaints.read_to_end(&mut text);
            }
            text
        });
        let deadline = Instant::now() + limit;
        let status = loop {
            if let Some(status) = child.try_wait()? {
                break status;
            }
            if Instant::now() >= deadline {
                child.kill()?;
                child.wait()?;
                return Err(GitError::TimedOut(args.join(" ")));
            }
            thread::sleep(POLL);
        };
        if status.success() {
            return Ok(());
        }
        let output = Output {
            status,
            stdout: Vec::new(),
            stderr: reader.join().unwrap_or_default(),
        };
        Err(failure(args, &output))
    }

    fn command(&self, args: &[&str]) -> Command {
        let mut command = Command::new("git");
        command.arg("-C").arg(self.dir);
        if self.literal {
            command.arg("--literal-pathspecs");
        }
        command.args(args).stdin(Stdio::null());
        for name in REPOSITORY_OVERRIDES {
            command.env_remove(name);
        }
        command
            .env("GIT_TERMINAL_PROMPT", "0")
            .env("GIT_OPTIONAL_LOCKS", "0");
        if isolated() {
            command
                .env("GIT_CONFIG_GLOBAL", "/dev/null")
                .env("GIT_CONFIG_NOSYSTEM", "1")
                .env("GIT_CONFIG_COUNT", ISOLATED_CONFIG.len().to_string());
            for (index, (key, value)) in ISOLATED_CONFIG.iter().enumerate() {
                command
                    .env(format!("GIT_CONFIG_KEY_{index}"), key)
                    .env(format!("GIT_CONFIG_VALUE_{index}"), value);
            }
        }
        command
    }
}

pub(crate) fn failure(args: &[&str], output: &Output) -> GitError {
    GitError::Command {
        args: args.iter().map(|arg| (*arg).to_owned()).collect(),
        stderr: String::from_utf8_lossy(&output.stderr).trim().to_owned(),
    }
}

pub(crate) fn args<'a>(parts: &[&[&'a str]]) -> Vec<&'a str> {
    parts.concat()
}
