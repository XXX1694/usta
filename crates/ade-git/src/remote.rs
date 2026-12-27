use std::fmt::Write;
use std::path::Path;
use std::time::Duration;

use crate::error::GitError;
use crate::limit::Limit;
use crate::repo;
use crate::run::Git;

const PUSH_LIMIT: Duration = Duration::from_secs(120);

pub fn push_limit() -> Limit {
    Limit::of(PUSH_LIMIT)
}

pub fn push(root: &Path) -> Result<(), GitError> {
    push_within(root, &push_limit())
}

pub fn push_within(root: &Path, limit: &Limit) -> Result<(), GitError> {
    let repo = repo::open(root)?;
    let branch = repo::branch(&repo)?.ok_or(GitError::Detached)?;
    if origin(&repo).is_none() {
        return Err(GitError::NoRemote);
    }
    let root = repo::root(&repo)?;
    let refspec = format!("refs/heads/{branch}:refs/heads/{branch}");
    let push = ["push", "--quiet", "--set-upstream", "origin", &refspec];
    Git::at(&root).runs_within(&push, limit)
}

pub fn has_origin(root: &Path) -> Result<bool, GitError> {
    Ok(origin(&repo::open(root)?).is_some())
}

pub fn set_origin(root: &Path, address: &str) -> Result<Option<String>, GitError> {
    let address = address.trim();
    let is_plain =
        !address.is_empty() && !address.starts_with('-') && !address.contains(char::is_whitespace);
    if !is_plain {
        return Err(GitError::InvalidName(address.to_owned()));
    }
    let repo = repo::open(root)?;
    let before = origin(&repo);
    let act = match before {
        Some(_) => "set-url",
        None => "add",
    };
    Git::at(&repo::root(&repo)?).run(&["remote", act, "origin", address])?;
    Ok(before)
}

pub fn restore_origin(root: &Path, before: Option<&str>) -> Result<(), GitError> {
    let root = repo::worktree(root)?;
    match before {
        Some(address) => Git::at(&root).run(&["remote", "set-url", "origin", address])?,
        None => Git::at(&root).run(&["remote", "remove", "origin"])?,
    };
    Ok(())
}

pub fn origin_address(root: &Path) -> Option<String> {
    origin(&repo::open(root).ok()?)
}

pub fn has_met_origin(root: &Path) -> bool {
    let known = ["for-each-ref", "--count=1", "refs/remotes/origin/"];
    Git::at(root)
        .output(&known)
        .is_ok_and(|answer| !answer.stdout.is_empty())
}

pub fn home_page(root: &Path) -> Option<String> {
    let url = origin(&repo::open(root).ok()?)?;
    github_project(&url).map(|project| format!("https://github.com/{project}"))
}

pub fn compare_url(root: &Path, base: &str) -> Result<Option<String>, GitError> {
    let repo = repo::open(root)?;
    let (Some(branch), Some(url)) = (repo::branch(&repo)?, origin(&repo)) else {
        return Ok(None);
    };
    Ok(github_project(&url).map(|project| {
        format!(
            "https://github.com/{project}/compare/{}...{}?expand=1",
            escaped(base),
            escaped(&branch)
        )
    }))
}

pub(crate) fn origin(repo: &gix::Repository) -> Option<String> {
    repo.config_snapshot()
        .string("remote.origin.url")
        .map(|url| repo::text(url.as_ref()))
}

fn github_project(url: &str) -> Option<String> {
    let (authority, path) = match url.trim().split_once("://") {
        Some((_, rest)) => rest.split_once('/')?,
        None => url.trim().split_once(':')?,
    };
    let host = authority
        .rsplit_once('@')
        .map_or(authority, |(_, host)| host);
    let host = host.split_once(':').map_or(host, |(host, _)| host);
    if !host.eq_ignore_ascii_case("github.com") {
        return None;
    }
    let path = path.trim_matches('/');
    let path = path.strip_suffix(".git").unwrap_or(path);
    let (owner, name) = path.split_once('/')?;
    let complete = !owner.is_empty() && !name.is_empty() && !name.contains('/');
    complete.then(|| format!("{owner}/{name}"))
}

fn escaped(name: &str) -> String {
    let mut text = String::with_capacity(name.len());
    for byte in name.bytes() {
        if byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'.' | b'_' | b'~' | b'/') {
            text.push(char::from(byte));
        } else {
            let _ = write!(text, "%{byte:02X}");
        }
    }
    text
}
