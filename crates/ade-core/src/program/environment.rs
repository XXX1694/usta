use std::ffi::OsString;
use std::fmt;
use std::os::unix::ffi::OsStringExt;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use super::{Program, is_runnable, places_to_look};
use crate::lack::Lack;

const ENV: &str = "/usr/bin/env";
const APART: &str = "-0";
const PATH: &str = "PATH";

#[derive(Clone, PartialEq, Eq)]
pub struct Environment(Arc<[(OsString, OsString)]>);

impl fmt::Debug for Environment {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        out.debug_tuple("Environment").field(&self.0.len()).finish()
    }
}

impl Environment {
    pub fn of_the_terminal(
        login_shell: &Path,
        folder: &Path,
        patience: Duration,
    ) -> Result<Self, Lack> {
        let env = Program::at(ENV).as_in_the_terminal(login_shell);
        let told = env.in_folder(folder).asked(&[APART], patience)?;
        Ok(Self::read(&told.printed))
    }

    pub fn of_this_process() -> Self {
        Self(std::env::vars_os().collect())
    }

    fn read(told: &[u8]) -> Self {
        let named = told.split(|byte| *byte == 0).filter_map(|told| {
            let at = told.iter().position(|byte| *byte == b'=')?;
            let word = |part: &[u8]| OsString::from_vec(part.to_vec());
            Some((word(&told[..at]), word(&told[at + 1..])))
        });
        Self(named.collect())
    }

    #[must_use]
    pub fn only(&self, keeps: impl Fn(&str) -> bool) -> Self {
        let kept = self.0.iter();
        let kept = kept.filter(|(name, _)| keeps(&name.to_string_lossy()));
        Self(kept.cloned().collect())
    }

    pub fn finds(&self, program: &str) -> Option<PathBuf> {
        let path = self.0.iter().find(|(name, _)| name == PATH);
        places_to_look(&[], path.map(|(_, path)| path.as_os_str()))
            .into_iter()
            .map(|folder| folder.join(program))
            .find(|candidate| is_runnable(candidate))
    }

    pub(super) fn all(&self) -> impl Iterator<Item = (&OsString, &OsString)> {
        self.0.iter().map(|(name, value)| (name, value))
    }
}
