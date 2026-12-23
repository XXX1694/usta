use std::fs::{self, OpenOptions};
use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use anyhow::{Result, bail};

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

    pub fn spend(&self, what: &str) -> Result<usize> {
        let Ok(_writing) = self.writing.lock() else {
            bail!("the ledger of live runs is broken");
        };
        let used = self.used();
        if used >= self.most {
            bail!("{used} live runs are used up, the limit is {}", self.most);
        }
        let mut file = OpenOptions::new()
            .create(true)
            .append(true)
            .open(&self.path)?;
        writeln!(file, "{what}")?;
        Ok(used + 1)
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
        assert_eq!(first.spend("a").unwrap(), 1);
        let mut second = Ledger::beside(&folder.path().join("two"));
        second.most = 2;
        assert_eq!(second.spend("b").unwrap(), 2);
        assert!(first.spend("c").is_err());
        assert_eq!(second.used(), 2);
    }
}
