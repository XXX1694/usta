use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use tempfile::TempDir;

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
    pub fn new() -> Repo {
        ade_git::isolate();
        let dir = tempfile::tempdir().unwrap();
        let base = dir.path().canonicalize().unwrap();
        let root = base.join("harbor");
        fs::create_dir(&root).unwrap();
        git(&root, &["init", "--quiet"]);
        let repo = Repo {
            _dir: dir,
            base,
            root,
        };
        repo.write("README.md", "# Harbor\n");
        repo.commit_all("initial");
        repo
    }

    pub fn git(&self, args: &[&str]) -> String {
        git(&self.root, args)
    }

    pub fn try_git(&self, args: &[&str]) -> bool {
        try_git(&self.root, args).status.success()
    }

    pub fn write(&self, relative: &str, content: &str) {
        write(&self.root, relative, content);
    }

    pub fn read(&self, relative: &str) -> String {
        fs::read_to_string(self.root.join(relative)).unwrap()
    }

    pub fn commit_all(&self, message: &str) {
        commit_all(&self.root, message);
    }
}

pub fn write(root: &Path, relative: &str, content: &str) {
    let path = root.join(relative);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, content).unwrap();
}

pub fn commit_all(root: &Path, message: &str) {
    git(root, &["add", "-A"]);
    git(root, &["commit", "--quiet", "-m", message]);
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

pub fn asked(dir: &Path, args: &[&str]) -> Command {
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

pub fn try_git(dir: &Path, args: &[&str]) -> Output {
    asked(dir, args).output().unwrap()
}

pub fn commit_all_at(root: &Path, message: &str, when: &str) {
    git(root, &["add", "-A"]);
    let mut commit = asked(root, &["commit", "--quiet", "-m", message]);
    let dated = commit
        .env("GIT_AUTHOR_DATE", when)
        .env("GIT_COMMITTER_DATE", when);
    let made = dated.output().unwrap();
    assert!(
        made.status.success(),
        "the commit of {when} failed: {}",
        String::from_utf8_lossy(&made.stderr)
    );
}

pub fn lines(count: usize) -> String {
    (1..=count).map(|line| format!("line {line}\n")).collect()
}
