use std::io::Write;
use std::path::Path;
use std::process::{Command, Output, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;

use ade_core::output_of;

use crate::error::GitError;
use crate::limit::{Ended, Limit, output_while, output_within};

static ISOLATED: AtomicBool = AtomicBool::new(false);

const ISOLATED_CONFIG: [(&str, &str); 6] = [
    ("user.name", "Usta"),
    ("user.email", "usta@example.invalid"),
    ("init.defaultBranch", "main"),
    ("commit.gpgsign", "false"),
    ("core.excludesFile", "/dev/null"),
    ("core.attributesFile", "/dev/null"),
];

const SHELL: &str = "/bin/sh";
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

pub fn isolate() {
    ISOLATED.store(true, Ordering::SeqCst);
}

pub(crate) fn isolated() -> bool {
    ISOLATED.load(Ordering::SeqCst)
}

pub(crate) struct Git<'a> {
    dir: &'a Path,
    literal: bool,
    set: Option<String>,
    told: Vec<(&'static str, String)>,
}

impl<'a> Git<'a> {
    pub(crate) fn at(dir: &'a Path) -> Self {
        Git {
            dir,
            literal: false,
            set: None,
            told: Vec::new(),
        }
    }

    pub(crate) fn dir(&self) -> &'a Path {
        self.dir
    }

    pub(crate) fn with(mut self, name: &'static str, value: &str) -> Self {
        self.told.push((name, value.to_owned()));
        self
    }

    pub(crate) fn set(mut self, name: &str, value: &str) -> Self {
        self.set = Some(format!("{name}={value}"));
        self
    }

    pub(crate) fn literal(mut self) -> Self {
        self.literal = true;
        self
    }

    pub(crate) fn output(&self, args: &[&str]) -> Result<Output, GitError> {
        Ok(output_of(&mut self.command(args))?)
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

    pub(crate) fn answer(&self, args: &[&str], input: &[u8]) -> Result<Vec<u8>, GitError> {
        let mut child = self
            .command(args)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()?;
        if let Some(mut pipe) = child.stdin.take() {
            pipe.write_all(input)?;
        }
        let output = child.wait_with_output()?;
        match output.status.success() {
            true => Ok(output.stdout),
            false => Err(failure(args, &output)),
        }
    }

    pub(crate) fn picks(&self, args: &[&str], input: Vec<u8>) -> Result<Vec<u8>, GitError> {
        let mut child = self
            .command(args)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()?;
        let pipe = child.stdin.take();
        let feeds = thread::spawn(move || pipe.map(|mut pipe| pipe.write_all(&input)));
        let output = child.wait_with_output()?;
        let _ = feeds.join();
        match output.status.code() {
            Some(0 | 1) => Ok(output.stdout),
            _ => Err(failure(args, &output)),
        }
    }

    pub(crate) fn is_on(&self, setting: &str) -> Result<bool, GitError> {
        let output = self.output(&["config", "--type=bool", "--get", setting])?;
        Ok(output.stdout.trim_ascii() == b"true")
    }

    pub(crate) fn script(
        &self,
        script: &str,
        given: &[&str],
        limit: &Limit,
    ) -> Result<Output, GitError> {
        let mut command = Command::new(SHELL);
        command.args(["-c", script, "usta"]).args(given);
        command.current_dir(self.dir);
        self.dress(&mut command);
        output_within(&mut command, limit)?.ok_or_else(|| GitError::TimedOut("script".to_owned()))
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

    pub(crate) fn finishes_within(&self, args: &[&str], limit: &Limit) -> Result<bool, GitError> {
        Ok(self.output_within(args, limit)?.status.success())
    }

    pub(crate) fn runs_within(&self, args: &[&str], limit: &Limit) -> Result<(), GitError> {
        let output = self.output_within(args, limit)?;
        if output.status.success() {
            Ok(())
        } else {
            Err(failure(args, &output))
        }
    }

    pub(crate) fn output_within(&self, args: &[&str], limit: &Limit) -> Result<Output, GitError> {
        output_within(&mut self.command(args), limit)?
            .ok_or_else(|| GitError::TimedOut(args.join(" ")))
    }

    pub(crate) fn prepared(&self, args: &[&str]) -> Command {
        self.command(args)
    }

    pub(crate) fn output_while(
        &self,
        args: &[&str],
        limit: &Limit,
        is_alone: impl FnMut() -> bool,
    ) -> Result<Ended, GitError> {
        Ok(output_while(&mut self.command(args), limit, is_alone)?)
    }

    fn command(&self, args: &[&str]) -> Command {
        let mut command = Command::new("git");
        command.arg("-C").arg(self.dir);
        if self.literal {
            command.arg("--literal-pathspecs");
        }
        if let Some(set) = &self.set {
            command.args(["-c", set]);
        }
        command.args(args);
        self.dress(&mut command);
        command
    }

    fn dress(&self, command: &mut Command) {
        command.stdin(Stdio::null());
        for name in REPOSITORY_OVERRIDES {
            command.env_remove(name);
        }
        command
            .env("GIT_TERMINAL_PROMPT", "0")
            .env("GIT_OPTIONAL_LOCKS", "0")
            .env("LANGUAGE", "en")
            .envs(self.told.iter().map(|(name, value)| (name, value)));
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

#[cfg(test)]
mod tests {
    use std::time::{Duration, Instant};

    use super::*;

    const LINGERS: &str = "alias.lingers=!printf said; printf wrong >&2; sleep 30 &";

    #[test]
    fn a_pipe_somebody_took_along_does_not_hold_git_for_ever() {
        isolate();
        let folder = tempfile::tempdir().unwrap();
        let git = Git::at(folder.path());
        git.run(&["init", "--quiet"]).unwrap();
        let begun = Instant::now();
        let output = git.output(&["-c", LINGERS, "lingers"]).unwrap();
        assert!(output.status.success());
        assert_eq!(output.stdout, b"said");
        assert_eq!(output.stderr, b"wrong");
        assert!(
            begun.elapsed() < Duration::from_secs(15),
            "git had ended long ago"
        );
    }
}
