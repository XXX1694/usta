pub mod include;
pub mod log;

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::thread;
use std::time::{Duration, Instant};

use ade_git::{trust, untrusted_commands};
use tempfile::TempDir;

use crate::script::script;

pub const LONG: Duration = Duration::from_secs(60);
const GIT: &str = "/usr/bin/git";

const IDENTITY: [&str; 12] = [
    "-c",
    "user.name=Usta",
    "-c",
    "user.email=usta@example.invalid",
    "-c",
    "init.defaultBranch=main",
    "-c",
    "commit.gpgsign=false",
    "-c",
    "core.excludesFile=/dev/null",
    "-c",
    "core.attributesFile=/dev/null",
];

const INHERITED: [&str; 4] = [
    "GIT_DIR",
    "GIT_WORK_TREE",
    "GIT_INDEX_FILE",
    "GIT_COMMON_DIR",
];

pub struct Repo {
    _dir: TempDir,
    pub base: PathBuf,
    pub root: PathBuf,
}

impl Repo {
    pub fn empty() -> Repo {
        ade_git::isolate();
        let dir = tempfile::tempdir().unwrap();
        let base = dir.path().canonicalize().unwrap();
        let root = base.join("work");
        fs::create_dir(&root).unwrap();
        git(&root, &["init", "--quiet"]);
        Repo {
            _dir: dir,
            base,
            root,
        }
    }

    pub fn new() -> Repo {
        let repo = Repo::empty();
        repo.write("README.md", "# Fixture\n");
        repo.commit_all("initial");
        repo
    }

    pub fn with_origin() -> Repo {
        let repo = Repo::new();
        let origin = repo.base.join("origin.git");
        git(
            &repo.base,
            &["init", "--quiet", "--bare", origin.to_str().unwrap()],
        );
        git(&origin, &["config", "receive.autogc", "false"]);
        repo.git(&["remote", "add", "origin", origin.to_str().unwrap()]);
        repo.git(&["push", "--quiet", "--set-upstream", "origin", "main"]);
        repo
    }

    pub fn git(&self, args: &[&str]) -> String {
        git(&self.root, args)
    }

    pub fn runs(&self, name: &str, command: &str) {
        self.git(&["config", name, command]);
        let commands = untrusted_commands(&self.root);
        trust(&self.root, &commands).unwrap();
    }

    pub fn path(&self, relative: &str) -> PathBuf {
        self.root.join(relative)
    }

    pub fn write(&self, relative: &str, content: &str) {
        write(&self.root, relative, content.as_bytes());
    }

    pub fn read(&self, relative: &str) -> String {
        fs::read_to_string(self.path(relative)).unwrap()
    }

    pub fn commit_all(&self, message: &str) -> String {
        self.git(&["add", "-A"]);
        self.git(&["commit", "--quiet", "-m", message]);
        self.git(&["rev-parse", "--short=7", "HEAD"])
    }

    pub fn hook(&self, name: &str, body: &str) {
        script(&self.path(".git/hooks").join(name), body);
    }

    pub fn worktree(&self, name: &str, branch: &str) -> PathBuf {
        let path = self.base.join(name);
        self.git(&[
            "worktree",
            "add",
            "--quiet",
            "-b",
            branch,
            path.to_str().unwrap(),
        ]);
        path.canonicalize().unwrap()
    }
}

pub fn write(root: &Path, relative: &str, content: &[u8]) {
    let path = root.join(relative);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, content).unwrap();
}

pub fn git(dir: &Path, args: &[&str]) -> String {
    let output = try_git(dir, args);
    assert!(
        output.status.success(),
        "git {args:?} failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8_lossy(&output.stdout).trim().to_owned()
}

pub fn try_git(dir: &Path, args: &[&str]) -> Output {
    plain_git(dir, args).output().unwrap()
}

pub fn plain_git(dir: &Path, args: &[&str]) -> Command {
    let mut command = Command::new(GIT);
    command.arg("-C").arg(dir).args(IDENTITY).args(args);
    for name in INHERITED {
        command.env_remove(name);
    }
    command
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env("GIT_TERMINAL_PROMPT", "0");
    command
}

pub fn lines(count: usize) -> String {
    (1..=count)
        .map(|number| format!("line {number}\n"))
        .collect()
}

pub fn replace_line(text: &str, number: usize, replacement: &str) -> String {
    text.split_inclusive('\n')
        .enumerate()
        .map(|(index, line)| {
            if index + 1 == number {
                format!("{replacement}\n")
            } else {
                line.to_owned()
            }
        })
        .collect()
}

pub fn files_of_point(repo: &Repo, session: &str, id: &str) -> String {
    let output = Command::new(GIT)
        .arg("--git-dir")
        .arg(repo.path(".git/usta/checkpoints"))
        .args(["ls-tree", "-r", "--name-only"])
        .arg(format!("refs/usta/{session}/{id}"))
        .env(
            "GIT_ALTERNATE_OBJECT_DIRECTORIES",
            repo.path(".git/objects"),
        )
        .output()
        .unwrap();
    assert!(output.status.success());
    String::from_utf8(output.stdout).unwrap()
}

pub fn wait_for(file: &Path) {
    let patience = Instant::now() + LONG;
    while !file.exists() {
        assert!(Instant::now() < patience, "{} never came", file.display());
        thread::sleep(Duration::from_millis(10));
    }
}

pub fn mark_of(repo: &Repo) -> String {
    let mark = fs::read_to_string(repo.path(".git/MERGE_HEAD"));
    format!("MERGE_HEAD {mark:?}")
}
