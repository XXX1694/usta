use std::io::ErrorKind;
use std::time::Duration;

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use crate::asked::revealed;
use crate::program::{Answer, Program, ProgramError, SILENT};
use crate::veil::without_keys;

const GITHUB: &str = "gh";
const GITHUB_WANTS_A_SIGN_IN: i32 = 4;
const LONGEST_SAID: usize = 300;
const EXPIRED: [&str; 3] = ["http 401", "401 unauthorized", "bad credentials"];
const NO_DAEMON: [&str; 3] = [
    "failed to connect to the docker api",
    "cannot connect to the docker daemon",
    "is the docker daemon running",
];
const NO_NETWORK: [&str; 9] = [
    "dial tcp",
    "proxyconnect",
    "no such host",
    "i/o timeout",
    "error connecting to",
    "network is unreachable",
    "could not resolve host",
    "tls handshake timeout",
    "connection refused",
];

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Lack {
    NoProgram,
    NotRunning,
    NoSignIn,
    SignInExpired,
    Offline,
    NotSeen { account: Option<String> },
    Limited { until: Option<DateTime<Utc>> },
    Moved,
    NotAllowed(String),
    TooOld(String),
    TimedOut,
    Said(String),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Remedy {
    Install,
    Start,
    SignIn,
    SignInAgain,
    Update,
    AskAgain,
}

impl Lack {
    pub fn heard(program: &str, answer: &Answer) -> Option<Lack> {
        if answer.is_good() {
            return None;
        }
        let complaint = answer.complaint();
        let said = complaint.to_lowercase();
        let has = |signs: &[&str]| signs.iter().any(|sign| said.contains(sign));
        Some(
            if program == GITHUB && answer.code == Some(GITHUB_WANTS_A_SIGN_IN) {
                Lack::NoSignIn
            } else if has(&EXPIRED) {
                Lack::SignInExpired
            } else if has(&NO_DAEMON) {
                Lack::NotRunning
            } else if has(&NO_NETWORK) {
                Lack::Offline
            } else {
                Lack::Said(in_short(&complaint))
            },
        )
    }

    pub fn remedy(&self) -> Option<Remedy> {
        match self {
            Lack::NoProgram => Some(Remedy::Install),
            Lack::NotRunning => Some(Remedy::Start),
            Lack::NoSignIn => Some(Remedy::SignIn),
            Lack::SignInExpired => Some(Remedy::SignInAgain),
            Lack::TooOld(_) => Some(Remedy::Update),
            Lack::TimedOut | Lack::Said(_) => Some(Remedy::AskAgain),
            Lack::Offline
            | Lack::NotSeen { .. }
            | Lack::Limited { .. }
            | Lack::Moved
            | Lack::NotAllowed(_) => None,
        }
    }

    pub fn may_pass(&self) -> bool {
        matches!(
            self,
            Lack::Offline | Lack::Limited { .. } | Lack::TimedOut | Lack::NotRunning
        )
    }
}

impl From<ProgramError> for Lack {
    fn from(error: ProgramError) -> Self {
        match error {
            ProgramError::Io(error) if error.kind() == ErrorKind::NotFound => Lack::NoProgram,
            ProgramError::TimedOut(_) => Lack::TimedOut,
            other => Lack::Said(in_short(&other.to_string())),
        }
    }
}

impl Program {
    pub fn asked(&self, args: &[&str], patience: Duration) -> Result<Answer, Lack> {
        let answer = self.ask(args, patience)?;
        match Lack::heard(&self.name(), &answer) {
            Some(lack) => Err(lack),
            None => Ok(answer),
        }
    }
}

pub fn in_short(said: &str) -> String {
    let hidden = without_keys(said);
    let plain = revealed(hidden.trim());
    if plain.is_empty() {
        return SILENT.to_owned();
    }
    plain.chars().take(LONGEST_SAID).collect()
}
