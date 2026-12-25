use std::path::Path;

use crate::error::GitError;
use crate::private::is_private;
use crate::run::Git;

const MOST_NEW_FILES: usize = 50;
const NEW: &str = "new file:";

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
    let new = git.run(&["ls-files", "--others", "--exclude-standard", "-z"])?;
    let new = String::from_utf8_lossy(&new).into_owned();
    let new: Vec<String> = new
        .split('\0')
        .filter(|name| !name.is_empty() && !is_private(name))
        .take(MOST_NEW_FILES)
        .map(|name| format!("{NEW} {name}\n"))
        .collect();
    if open.is_empty() {
        return Ok(ToCommit {
            files: new.concat(),
            diff: String::new(),
        });
    }
    let told = |how: &[&str]| {
        let whole: Vec<&str> = how.iter().chain(&["--"]).chain(&open).copied().collect();
        git.run(&whole)
            .map(|told| String::from_utf8_lossy(&told).into_owned())
    };
    Ok(ToCommit {
        files: told(&["diff", "HEAD", "--no-ext-diff", "--stat"])? + &new.concat(),
        diff: told(&[
            "diff",
            "HEAD",
            "--no-ext-diff",
            "--no-color",
            "--no-textconv",
        ])?,
    })
}
