use std::fs::{self, OpenOptions};
use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use anyhow::{Result, bail};

use crate::limits::Halt;

const FILE: &str = "live-runs.log";
const MOST: usize = 90;
const MOST_VARIABLE: &str = "USTA_BENCH_MOST_RUNS";

pub struct Ledger {
    path: PathBuf,
    most: usize,
    writing: Mutex<()>,
}

impl Ledger {
    pub fn beside(out: &Path) -> Self {
        let folder = out.parent().unwrap_or(out);
        let most = std::env::var(MOST_VARIABLE)
            .ok()
            .and_then(|text| text.parse().ok())
            .unwrap_or(MOST);
        Self {
            path: folder.join(FILE),
            most,
            writing: Mutex::new(()),
        }
    }

    pub fn used(&self) -> usize {
        fs::read_to_string(&self.path).map_or(0, |text| text.lines().count())
    }

    pub fn most(&self) -> usize {
        self.most
    }

    pub fn spend(&self, what: &str, runs: usize) -> Result<usize> {
        let Ok(_writing) = self.writing.lock() else {
            bail!("the ledger of live runs is broken");
        };
        let used = self.used();
        if used + runs > self.most {
            bail!(Halt(format!(
                "{used} live runs are used up, the limit is {} and {what} counts as {runs}",
                self.most
            )));
        }
        let mut file = OpenOptions::new()
            .create(true)
            .append(true)
            .open(&self.path)?;
        file.write_all(format!("{what}\n").repeat(runs).as_bytes())?;
        Ok(used + runs)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn live_runs_are_counted_across_folders_and_stop_at_the_limit() {
        let folder = tempfile::tempdir().unwrap();
        let mut first = Ledger::beside(&folder.path().join("one"));
        first.most = 2;
        assert_eq!(first.spend("a", 1).unwrap(), 1);
        let mut second = Ledger::beside(&folder.path().join("two"));
        second.most = 2;
        assert_eq!(second.spend("b", 1).unwrap(), 2);
        assert!(first.spend("c", 1).is_err());
        assert_eq!(second.used(), 2);
    }

    #[test]
    fn a_long_session_counts_as_many_runs_as_it_has_tasks_and_is_not_begun_without_them() {
        let folder = tempfile::tempdir().unwrap();
        let mut ledger = Ledger::beside(&folder.path().join("one"));
        ledger.most = 5;
        assert_eq!(ledger.spend("chain", 4).unwrap(), 4);
        let refused = ledger.spend("chain", 4).unwrap_err();
        assert!(refused.downcast_ref::<Halt>().is_some());
        assert_eq!(ledger.used(), 4);
        assert_eq!(ledger.spend("small", 1).unwrap(), 5);
    }
}
