use std::ffi::OsString;
use std::fmt;
use std::os::unix::ffi::OsStringExt;
use std::path::Path;
use std::sync::Arc;
use std::time::Duration;

use super::Program;
use crate::lack::Lack;

const ENV: &str = "/usr/bin/env";
const APART: &str = "-0";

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

    fn read(told: &[u8]) -> Self {
        let named = told.split(|byte| *byte == 0).filter_map(|told| {
            let at = told.iter().position(|byte| *byte == b'=')?;
            let word = |part: &[u8]| OsString::from_vec(part.to_vec());
            Some((word(&told[..at]), word(&told[at + 1..])))
        });
        Self(named.collect())
    }

    pub(super) fn all(&self) -> impl Iterator<Item = (&OsString, &OsString)> {
        self.0.iter().map(|(name, value)| (name, value))
    }
}
