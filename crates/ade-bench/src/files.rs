use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use anyhow::{Context as _, Result, bail};

const AUTHOR: [&str; 4] = [
    "-c",
    "user.name=Bench",
    "-c",
    "user.email=bench@example.invalid",
];

const PUBLISHED: &str = "XXX1694/usta";
const BUILT_FROM: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../..");
pub const ROOT_VARIABLE: &str = "USTA_BENCH_SOURCES";

pub fn root() -> PathBuf {
    let named = std::env::var_os(ROOT_VARIABLE).map(PathBuf::from);
    let root = named.unwrap_or_else(|| PathBuf::from(BUILT_FROM));
    std::path::absolute(&root).unwrap_or(root)
}

pub fn yard() -> Result<PathBuf> {
    let home = std::env::var_os("HOME").context("HOME is not set")?;
    Ok(PathBuf::from(home).join(".cache").join("usta-bench"))
}

pub fn clone_folder(from: &Path, to: &Path) -> Result<()> {
    if let Some(parent) = to.parent() {
        fs::create_dir_all(parent)?;
    }
    let status = Command::new("/bin/cp")
        .args(["-R", "-c"])
        .arg(from)
        .arg(to)
        .status()?;
    if !status.success() {
        bail!("copying {from:?} to {to:?} failed");
    }
    Ok(())
}

pub fn lay_over(from: &Path, to: &Path) -> Result<()> {
    for entry in fs::read_dir(from).with_context(|| format!("reading {from:?}"))? {
        let entry = entry?;
        let target = to.join(entry.file_name());
        if entry.file_type()?.is_dir() {
            fs::create_dir_all(&target)?;
            lay_over(&entry.path(), &target)?;
        } else {
            fs::copy(entry.path(), &target)?;
        }
    }
    Ok(())
}

pub fn git(repo: &Path, arguments: &[&str]) -> Result<String> {
    let output = Command::new("git")
        .args(AUTHOR)
        .args(arguments)
        .current_dir(repo)
        .output()
        .context("starting git")?;
    if !output.status.success() {
        bail!(
            "git {} failed: {}",
            arguments.join(" "),
            String::from_utf8_lossy(&output.stderr).trim()
        );
    }
    Ok(String::from_utf8_lossy(&output.stdout).trim().to_owned())
}

pub fn sources() -> Vec<String> {
    let here = root();
    let shared = git(
        &here,
        &["rev-parse", "--path-format=absolute", "--git-common-dir"],
    );
    let main = shared
        .ok()
        .and_then(|folder| Some(Path::new(&folder).parent()?.to_string_lossy().into_owned()));
    let own = here.canonicalize().ok();
    main.into_iter()
        .chain(own.map(|own| own.to_string_lossy().into_owned()))
        .chain([PUBLISHED.to_owned()])
        .collect()
}

pub fn run_script(script: &Path, repo: &Path) -> Result<()> {
    if !script.is_file() {
        return Ok(());
    }
    let output = Command::new("/bin/sh")
        .arg(script)
        .current_dir(repo)
        .env("SETUP", script.parent().unwrap_or(script))
        .env("USTA", root())
        .output()?;
    if !output.status.success() {
        bail!(
            "{script:?} failed: {}",
            String::from_utf8_lossy(&output.stderr)
        );
    }
    Ok(())
}

pub fn start_repository(task: &Path, repo: &Path) -> Result<String> {
    clone_folder(&task.join("repo"), repo)?;
    run_script(&task.join("setup/setup.sh"), repo)?;
    git(repo, &["init", "--quiet", "--initial-branch=main"])?;
    git(repo, &["config", "user.name", "Bench"])?;
    git(repo, &["config", "user.email", "bench@example.invalid"])?;
    git(repo, &["add", "--all"])?;
    git(repo, &["commit", "--quiet", "--message=start"])?;
    git(repo, &["rev-parse", "HEAD"])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_repository_starts_with_one_commit_and_its_setup_done() {
        let folder = tempfile::tempdir().unwrap();
        let task = folder.path().join("task");
        fs::create_dir_all(task.join("repo/src")).unwrap();
        fs::create_dir_all(task.join("setup")).unwrap();
        fs::write(task.join("repo/src/a.txt"), "a").unwrap();
        fs::write(task.join("setup/setup.sh"), "echo made > made.txt\n").unwrap();
        let repo = folder.path().join("work/repo");
        let base = start_repository(&task, &repo).unwrap();
        assert_eq!(base.len(), 40);
        assert_eq!(git(&repo, &["rev-list", "--count", "HEAD"]).unwrap(), "1");
        assert_eq!(git(&repo, &["ls-files"]).unwrap(), "made.txt\nsrc/a.txt");
        assert_eq!(git(&repo, &["status", "--porcelain"]).unwrap(), "");
    }
}
