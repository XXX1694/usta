use std::path::PathBuf;

#[derive(Debug, thiserror::Error)]
pub enum GitError {
    #[error("{0} is not inside a git repository with a worktree")]
    NotARepository(PathBuf),
    #[error("git {} failed: {stderr}", args.join(" "))]
    Command { args: Vec<String>, stderr: String },
    #[error("git did not finish `{0}` in time")]
    TimedOut(String),
    #[error("the commit message is empty")]
    EmptyMessage,
    #[error("there is nothing to commit")]
    NothingToCommit,
    #[error("the file changed since this diff was taken")]
    Stale,
    #[error("{0} is staged with other edits of these lines, take it out of the next commit first")]
    PartlyStaged(String),
    #[error("{0} has merge conflicts, resolve them first")]
    Conflicted(String),
    #[error("the repository has no remote named origin")]
    NoRemote,
    #[error("HEAD is detached, there is no branch to work with")]
    Detached,
    #[error("every slot of the pool is in use")]
    PoolFull,
    #[error("the slot has uncommitted changes")]
    SlotDirty,
    #[error("the main worktree is not ready: {0}")]
    MainNotReady(String),
    #[error("slot {0} now serves another session")]
    SlotTaken(u8),
    #[error("there is no slot {0}")]
    NoSuchSlot(u8),
    #[error("{0} is not a usable branch or revision name")]
    InvalidName(String),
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

impl From<gix::Error> for GitError {
    fn from(error: gix::Error) -> Self {
        GitError::Read(Box::new(error))
    }
}
