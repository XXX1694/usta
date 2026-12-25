use std::path::Path;

use crate::error::GitError;
use crate::private::is_private;
use crate::run::Git;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ToCommit {
    pub files: String,
    pub diff: String,
}

pub fn to_commit(root: &Path) -> Result<ToCommit, GitError> {
    let git = Git::at(root).literal();
    let named = git.run(&["diff", "HEAD", "--name-only", "-z", "--no-ext-diff"])?;
    let named = String::from_utf8_lossy(&named).into_owned();
    let open: Vec<&str> = named
        .split('\0')
        .filter(|name| !name.is_empty() && !is_private(name))
        .collect();
    if open.is_empty() {
        return Ok(ToCommit::default());
    }
    let told = |how: &[&str]| {
        let whole: Vec<&str> = how.iter().chain(&["--"]).chain(&open).copied().collect();
        git.run(&whole)
            .map(|told| String::from_utf8_lossy(&told).into_owned())
    };
    Ok(ToCommit {
        files: told(&["diff", "HEAD", "--no-ext-diff", "--stat"])?,
        diff: told(&[
            "diff",
            "HEAD",
            "--no-ext-diff",
            "--no-color",
            "--no-textconv",
        ])?,
    })
}
