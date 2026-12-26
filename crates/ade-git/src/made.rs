use std::path::Path;

use crate::error::GitError;
use crate::history::CommitId;
use crate::run::Git;
use crate::since::where_it_left;

const HEAD: &str = "HEAD";
const UPSTREAM: &str = "@{upstream}";
const FORMAT: &str = "--format=%x1e%H%x1f%ct%x1f%s";
const COMMIT: char = '\u{1e}';
const FIELD: char = '\u{1f}';

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Since<'a> {
    TheServer,
    Base(&'a str),
    Ever,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Made {
    pub id: CommitId,
    pub at: i64,
    pub subject: String,
    pub paths: Vec<String>,
    pub files: u32,
    pub added: u32,
    pub removed: u32,
}

fn counted<'a>(
    told: &'a str,
    more: &mut impl Iterator<Item = &'a str>,
) -> Option<(u32, u32, Vec<&'a str>)> {
    let mut parts = told.trim_start_matches('\n').splitn(3, '\t');
    let mut count = || parts.next().map(|count| count.parse().unwrap_or(0u32));
    let (added, removed) = (count()?, count()?);
    let paths = match parts.next()? {
        "" => more.take(2).collect(),
        path => vec![path],
    };
    Some((added, removed, paths))
}

impl Made {
    fn read(told: &str) -> Option<Self> {
        let mut parts = told.split('\0');
        let mut head = parts.next()?.splitn(3, FIELD);
        let mut made = Self {
            id: CommitId::parse(head.next()?)?,
            at: head.next()?.parse().ok()?,
            subject: head.next()?.to_owned(),
            paths: Vec::new(),
            files: 0,
            added: 0,
            removed: 0,
        };
        while let Some(told) = parts.next() {
            let Some((added, removed, paths)) = counted(told, &mut parts) else {
                continue;
            };
            made.files = made.files.saturating_add(1);
            made.added = made.added.saturating_add(added);
            made.removed = made.removed.saturating_add(removed);
            made.paths.extend(paths.into_iter().map(ToOwned::to_owned));
        }
        Some(made)
    }
}

fn range(git: &Git<'_>, since: Since<'_>) -> Result<String, GitError> {
    Ok(match since {
        Since::TheServer => format!("{UPSTREAM}..{HEAD}"),
        Since::Ever => HEAD.to_owned(),
        Since::Base(base) => format!("{}..{HEAD}", where_it_left(git, base)?),
    })
}

pub fn commits_made(root: &Path, since: Since<'_>, most: usize) -> Result<Vec<Made>, GitError> {
    let git = Git::at(root);
    let (count, range) = (format!("--max-count={most}"), range(&git, since)?);
    let asks = ["log", "-z", "--numstat", FORMAT, &count, &range, "--"];
    let told = git.run(&asks)?;
    let told = String::from_utf8_lossy(&told);
    Ok(told.split(COMMIT).filter_map(Made::read).collect())
}
