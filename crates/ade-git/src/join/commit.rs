use crate::error::GitError;
use crate::limit::Limit;
use crate::run::{Git, args};
use crate::undo::Before;

const BRANCHES: &str = "refs/heads/";
const OF_A_SERVER: &str = "refs/remotes/";

pub(super) fn message(git: &Git<'_>, before: &Before) -> Result<String, GitError> {
    let named = before.named();
    let whole = git.text(&["rev-parse", "--symbolic-full-name", named])?;
    let kind = match whole.as_str() {
        whole if whole.starts_with(BRANCHES) => "branch",
        whole if whole.starts_with(OF_A_SERVER) => "remote-tracking branch",
        _ => "commit",
    };
    let line = format!("{}\t\t{kind} '{named}' of .\n", before.theirs());
    let told = git.answer(&["fmt-merge-msg"], line.as_bytes())?;
    Ok(String::from_utf8_lossy(&told).into_owned())
}

pub(super) fn commit(
    git: &Git<'_>,
    before: &Before,
    (tree, message): (&str, &str),
    limit: &Limit,
) -> Result<String, GitError> {
    if message.trim().is_empty() {
        return Err(GitError::EmptyMessage);
    }
    if git.is_on("merge.verifySignatures")? {
        git.run(&["verify-commit", before.theirs()])?;
    }
    let signs: &[&str] = match git.is_on("commit.gpgSign")? {
        true => &["-S"],
        false => &[],
    };
    let parents = ["-p", before.head(), "-p", before.theirs()];
    let made = [&["commit-tree"], signs, &parents, &["-m", message, tree]];
    let told = git.told_within(&args(&made), limit)?;
    Ok(String::from_utf8_lossy(&told).trim().to_owned())
}
