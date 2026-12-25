use std::path::Path;

use crate::error::GitError;
use crate::history::CommitId;
use crate::run::Git;
use crate::since::where_it_left;

const HEAD: &str = "HEAD";
const UPSTREAM: &str = "@{upstream}";
const FORMAT: &str = "--format=%x1e%H%x1f%s";
const COMMIT: char = '\u{1e}';
const FIELD: char = '\u{1f}';

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Since<'a> {
    TheServer,
    Base(&'a str),
    TheOneBefore,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Made {
    pub id: CommitId,
    pub subject: String,
    pub files: u32,
    pub added: u32,
    pub removed: u32,
}

impl Made {
    fn read(told: &str) -> Option<Self> {
        let mut lines = told.lines();
        let (id, subject) = lines.next()?.split_once(FIELD)?;
        let made = Self {
            id: CommitId::parse(id)?,
            subject: subject.to_owned(),
            files: 0,
            added: 0,
            removed: 0,
        };
        let counts = lines.filter_map(|line| {
            let mut parts = line.splitn(3, '\t');
            let mut count = || parts.next().map(|count| count.parse().unwrap_or(0u32));
            let (added, removed) = (count()?, count()?);
            parts.next().map(|_| (added, removed))
        });
        Some(counts.fold(made, |made, (added, removed)| Self {
            files: made.files.saturating_add(1),
            added: made.added.saturating_add(added),
            removed: made.removed.saturating_add(removed),
            ..made
        }))
    }
}

fn range(git: &Git<'_>, since: Since<'_>) -> Result<String, GitError> {
    Ok(match since {
        Since::TheServer => format!("{UPSTREAM}..{HEAD}"),
        Since::TheOneBefore => HEAD.to_owned(),
        Since::Base(base) => format!("{}..{HEAD}", where_it_left(git, base)?),
    })
}

pub fn commits_made(root: &Path, since: Since<'_>, most: usize) -> Result<Vec<Made>, GitError> {
    let git = Git::at(root);
    let most = match since {
        Since::TheOneBefore => 1,
        _ => most,
    };
    let (count, range) = (format!("--max-count={most}"), range(&git, since)?);
    let asks = ["log", "--numstat", FORMAT, &count, &range, "--"];
    let told = git.run(&asks)?;
    let told = String::from_utf8_lossy(&told);
    Ok(told.split(COMMIT).filter_map(Made::read).collect())
}
