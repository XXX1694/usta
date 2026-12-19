use std::path::PathBuf;

#[derive(Debug, thiserror::Error)]
pub enum TerminalError {
    #[error("the working directory {0} does not exist")]
    MissingDirectory(PathBuf),
    #[error("failed to start the terminal process: {0}")]
    Spawn(#[from] std::io::Error),
}
