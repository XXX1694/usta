#[derive(Debug, thiserror::Error)]
pub enum FileError {
    #[error("this file may not be read")]
    NoPermission,
    #[error("the file cannot be read: {0}")]
    Read(#[source] std::io::Error),
}

impl From<std::io::Error> for FileError {
    fn from(error: std::io::Error) -> Self {
        match error.kind() {
            std::io::ErrorKind::PermissionDenied => FileError::NoPermission,
            _ => FileError::Read(error),
        }
    }
}
