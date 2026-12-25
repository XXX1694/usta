use std::fs::{self, OpenOptions};
use std::io::{self, BufRead, BufReader, Read, Write};
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use ade_core::SessionId;
use ade_project::knowledge::{Owner, Seen, SeenAs};
use ade_project::safe::private_folder;
use serde::{Deserialize, Serialize};

use crate::transcript::{Entry, entries};

const FOLDER: &str = "loaded";
const LONGEST_FILE: u64 = 256 * 1024;
const MOST_FILES: usize = 100;
const ONE_START: Duration = Duration::from_secs(60);
const OUT_OF_ORDER: Duration = Duration::from_secs(2);
const FAR_ENOUGH: u64 = 32 * 1024 * 1024;

#[derive(Clone, Debug, Default, PartialEq, Deserialize, Serialize)]
pub struct LoadedRule {
    #[serde(default)]
    pub file_path: PathBuf,
    #[serde(default)]
    pub memory_type: String,
    #[serde(default)]
    pub load_reason: String,
}

#[derive(Deserialize, Serialize)]
struct Noted {
    at: u64,
    #[serde(flatten)]
    rule: LoadedRule,
}

impl Noted {
    fn when(&self) -> SystemTime {
        UNIX_EPOCH + Duration::from_millis(self.at)
    }

    fn begins(&self) -> bool {
        matches!(self.rule.load_reason.as_str(), "session_start" | "compact")
    }

    fn is_brought(&self) -> bool {
        self.rule.load_reason == "include"
    }
}

#[derive(Clone, Debug)]
pub struct LoadedRules {
    folder: PathBuf,
}

impl LoadedRules {
    pub fn at(home: &Path) -> Self {
        Self {
            folder: home.join(FOLDER),
        }
    }

    fn file(&self, session: SessionId) -> PathBuf {
        self.folder.join(format!("{session}.jsonl"))
    }

    pub(crate) async fn note(&self, session: SessionId, rule: LoadedRule) {
        let rules = self.clone();
        let written = tokio::task::spawn_blocking(move || rules.write(session, rule)).await;
        match written {
            Ok(Ok(())) => {}
            Ok(Err(error)) => tracing::warn!(%error, "a loaded rule could not be noted"),
            Err(error) => tracing::warn!(%error, "the note of a loaded rule stopped"),
        }
    }

    fn write(&self, session: SessionId, rule: LoadedRule) -> io::Result<()> {
        let file = self.file(session);
        match fs::metadata(&file) {
            Ok(found) if found.len() > LONGEST_FILE => return Ok(()),
            Ok(_) => {}
            Err(_) => {
                private_folder(&self.folder)?;
                self.sweep();
            }
        }
        let since = SystemTime::now().duration_since(UNIX_EPOCH);
        let at = since.map_or(0, |since| since.as_millis());
        let noted = Noted {
            at: u64::try_from(at).unwrap_or(u64::MAX),
            rule,
        };
        let mut line = serde_json::to_vec(&noted)?;
        line.push(b'\n');
        let mut kept = OpenOptions::new().create(true).append(true).open(file)?;
        kept.write_all(&line)
    }

    fn sweep(&self) {
        let Ok(entries) = fs::read_dir(&self.folder) else {
            return;
        };
        let mut files: Vec<(SystemTime, PathBuf)> = entries
            .flatten()
            .filter_map(|entry| Some((entry.metadata().ok()?.modified().ok()?, entry.path())))
            .collect();
        files.sort_unstable();
        let spare = files.len().saturating_sub(MOST_FILES - 1);
        for (_, file) in files.into_iter().take(spare) {
            let _ = fs::remove_file(file);
        }
    }

    pub fn of(&self, session: SessionId) -> Vec<Seen> {
        let text = fs::read_to_string(self.file(session)).unwrap_or_default();
        let noted: Vec<Noted> = text
            .lines()
            .filter_map(|line| serde_json::from_str(line).ok())
            .collect();
        let starts = || noted.iter().filter(|noted| noted.begins()).map(Noted::when);
        let Some(last) = starts().max() else {
            return Vec::new();
        };
        let begun = starts()
            .filter(|at| *at + ONE_START >= last)
            .min()
            .unwrap_or(last);
        noted
            .iter()
            .filter(|noted| noted.when() + OUT_OF_ORDER >= begun)
            .map(|noted| Seen {
                file: noted.rule.file_path.clone(),
                owner: owner_of(&noted.rule.memory_type),
                how: match noted.begins()
                    || (noted.is_brought() && noted.when() <= last + ONE_START)
                {
                    true => SeenAs::Begun,
                    false => SeenAs::Touched,
                },
                at: noted.when(),
            })
            .collect()
    }
}

fn owner_of(memory_type: &str) -> Owner {
    match memory_type {
        "Managed" => Owner::Organization,
        "User" => Owner::Mine,
        "Local" => Owner::MineHere,
        _ => Owner::Project,
    }
}

pub fn first_request(transcript: &Path) -> Option<usize> {
    let file = fs::File::open(transcript).ok()?;
    let mut lines = BufReader::new(file.take(FAR_ENOUGH));
    let mut line = Vec::new();
    loop {
        line.clear();
        if lines.read_until(b'\n', &mut line).ok()? == 0 {
            return None;
        }
        let used = entries(&line).into_iter().find_map(|entry| match entry {
            Entry::Usage { used_tokens } if used_tokens > 0 => Some(used_tokens),
            _ => None,
        });
        if let Some(used) = used {
            return usize::try_from(used).ok();
        }
    }
}
