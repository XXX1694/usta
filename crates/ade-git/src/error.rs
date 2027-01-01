use std::path::PathBuf;
use std::time::Duration;

use crate::halfway::Halfway;
use crate::trust::FolderCommand;

#[derive(Debug, thiserror::Error)]
pub enum GitError {
    #[error("{0} is not inside a git repository with a worktree")]
    NotARepository(PathBuf),
    #[error("there is no folder at {0}")]
    NoFolder(PathBuf),
    #[error("Usta was taken out of {0} and keeps no earlier states of files there")]
    TakenOut(PathBuf),
    #[error("nobody agreed to these settings of git in this folder:\n{}", listed(.0))]
    Untrusted(Vec<FolderCommand>),
    #[error("the repository at {0} cannot be read")]
    Unreadable(PathBuf),
    #[error("git {} failed{}", args.join(" "), reason(stderr))]
    Command { args: Vec<String>, stderr: String },
    #[error("git did not finish `{0}` in time")]
    TimedOut(String),
    #[error(
        "nothing was committed: a git hook or the signing did not finish in {}, so it was stopped",
        minutes(*.0)
    )]
    CommitStopped(Duration),
    #[error("the merge did not finish in {}, so it was stopped and taken back", minutes(*.0))]
    MergeStopped(Duration),
    #[error("the merge stands, somebody else worked here while it ran: {0}")]
    LeftStanding(#[source] Box<GitError>),
    #[error("a part of the merge is still in this folder, and no merge is under way")]
    PartlyThere(#[source] Box<GitError>),
    #[error("somebody else worked in this folder while the merge ran, so it stepped back")]
    Disturbed,
    #[error("somebody else worked in this folder while a check kept the changes in the stash")]
    DisturbedWhileHidden,
    #[error("the merge is made, and somebody went on working in this folder meanwhile")]
    WentOn,
    #[error("these files have changes nobody committed: {}", .0.join(", "))]
    EditsInTheWay(Vec<String>),
    #[error("these files are only on this Mac, and the server brings its own: {}", .0.join(", "))]
    InTheWay(Vec<String>),
    #[error("a {0} is not finished here")]
    Unfinished(Halfway),
    #[error("the commit message is empty")]
    EmptyMessage,
    #[error("there is nothing to commit")]
    NothingToCommit,
    #[error("the file changed since this diff was taken")]
    Stale,
    #[error("these files changed since the list was read: {}", .0.join(", "))]
    ChangedMeanwhile(Vec<String>),
    #[error("{0} is staged with other edits of these lines, unstage it first")]
    PartlyStaged(String),
    #[error("{0} has merge conflicts, resolve them first")]
    Conflicted(String),
    #[error("the repository has no remote named origin")]
    NoRemote,
    #[error("origin has a history of its own, with {}", .0.join(", "))]
    Strangers(Vec<String>),
    #[error(
        "{files} new files with {megabytes} MB are too much to keep, add what is built or \
         downloaded to .gitignore"
    )]
    TooMuchToKeep { files: usize, megabytes: u64 },
    #[error("HEAD is detached, check out a branch first")]
    Detached,
    #[error("every slot of the pool is in use")]
    PoolFull,
    #[error("{needed} slots are needed at once, {free} are free")]
    TooFewSlots { needed: usize, free: usize },
    #[error("no slot of the pool is free, some hold files that only they have")]
    PoolKeeps,
    #[error("slot {0} holds files that only it has")]
    SlotKeeps(u8),
    #[error("the worktree has uncommitted changes")]
    SlotDirty,
    #[error("the main worktree is not ready: {0}")]
    MainNotReady(NotReady),
    #[error("slot {0} now serves another session")]
    SlotTaken(u8),
    #[error("there is no slot {0}")]
    NoSuchSlot(u8),
    #[error("{0} is not a usable branch or revision name")]
    InvalidName(String),
    #[error("there is already a branch named {0}")]
    BranchExists(String),
    #[error("{0} is not a path inside the repository")]
    InvalidPath(String),
    #[error("{0} is not a slot directory of this pool")]
    OutsidePool(PathBuf),
    #[error("the lease {path} cannot be read: {reason}")]
    Lease { path: PathBuf, reason: String },
    #[error("the repository cannot be read: {0}")]
    Read(#[from] Box<gix::Error>),
    #[error("the folder cannot be watched: {0}")]
    Watch(#[from] notify::Error),
    #[error(transparent)]
    Io(#[from] std::io::Error),
}

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum NotReady {
    #[error("its HEAD is detached")]
    Detached,
    #[error("it is on {current}, not on {into}")]
    OnAnotherBranch { current: String, into: String },
    #[error("a {0} is not finished in it")]
    Unfinished(Halfway),
    #[error("it has uncommitted changes")]
    Uncommitted,
}

impl From<gix::Error> for GitError {
    fn from(error: gix::Error) -> Self {
        GitError::Read(Box::new(error))
    }
}

impl GitError {
    pub fn in_short(&self) -> String {
        let whole = format!("{self:?}");
        let ends = whole.find(|letter: char| !letter.is_ascii_alphanumeric());
        let kind = &whole[..ends.unwrap_or(whole.len())];
        match self {
            GitError::Command { args, .. } => match args.first().filter(|word| is_plain(word)) {
                Some(word) => format!("{kind} {word}"),
                None => kind.to_owned(),
            },
            GitError::LeftStanding(inner) | GitError::PartlyThere(inner) => {
                format!("{kind} {}", inner.in_short())
            }
            GitError::Io(error) => format!("{kind} {:?}", error.kind()),
            _ => kind.to_owned(),
        }
    }
}

fn is_plain(word: &str) -> bool {
    word.chars()
        .all(|letter| letter.is_ascii_lowercase() || letter == '-')
}

fn reason(stderr: &str) -> String {
    if stderr.is_empty() {
        String::new()
    } else {
        format!(": {stderr}")
    }
}

fn listed(commands: &[FolderCommand]) -> String {
    let lines: Vec<String> = commands.iter().map(FolderCommand::to_string).collect();
    lines.join("\n")
}

fn minutes(limit: Duration) -> String {
    match limit.as_secs().div_ceil(60) {
        0 | 1 => "a minute".to_owned(),
        many => format!("{many} minutes"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn in_short_it_names_the_fault_and_nothing_of_the_person() {
        let command = GitError::Command {
            args: vec!["branch".to_owned(), "payroll-anna".to_owned()],
            stderr: "fatal: a branch named 'payroll-anna' already exists".to_owned(),
        };
        let option = GitError::Command {
            args: vec!["user.name=Anna".to_owned()],
            stderr: String::new(),
        };
        let missing = std::io::Error::from(std::io::ErrorKind::NotFound);
        for (error, said) in [
            (
                GitError::BranchExists("payroll-anna".to_owned()),
                "BranchExists",
            ),
            (
                GitError::EditsInTheWay(vec!["salaries.csv".to_owned()]),
                "EditsInTheWay",
            ),
            (
                GitError::NotARepository("/Users/anna/shop".into()),
                "NotARepository",
            ),
            (
                GitError::LeftStanding(Box::new(command)),
                "LeftStanding Command branch",
            ),
            (option, "Command"),
            (GitError::Io(missing), "Io NotFound"),
            (GitError::PoolFull, "PoolFull"),
        ] {
            assert_eq!(error.in_short(), said);
        }
    }
}
