use std::io;

#[derive(Debug, thiserror::Error)]
pub(super) enum Fault {
    #[error("{0} could not be loaded: {1}")]
    NotLoaded(String, String),
    #[error("this Xcode has no {0}")]
    Missing(String),
    #[error("{what} is not the same in this Xcode: expected {expected}, found {found}")]
    Changed {
        what: &'static str,
        expected: String,
        found: String,
    },
    #[error("{0}")]
    NotReady(String),
    #[error("{0}")]
    Broken(String),
    #[error("the system refused {0} with {1:#x}")]
    Mach(&'static str, i32),
    #[error(transparent)]
    Io(#[from] io::Error),
}

impl Fault {
    pub(super) fn is_for_good(&self) -> bool {
        matches!(
            self,
            Fault::NotLoaded(..) | Fault::Missing(_) | Fault::Changed { .. }
        )
    }
}
