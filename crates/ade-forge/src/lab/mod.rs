mod door;
mod issues;
mod talk;
mod told;
mod write;
mod wrong;

use std::collections::{HashMap, HashSet};
use std::fmt::Write as _;
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, PoisonError};
use std::time::Duration;

use ade_core::forge::{PrId, Repo, named};
use ade_core::lack::Lack;
use ade_core::program::{Answer, Program};
use serde::Deserialize;
use serde::de::DeserializeOwned;

use crate::hub::not_understood;
use wrong::lack_of;

const SOON: Duration = Duration::from_secs(20);
const PATIENT: Duration = Duration::from_secs(60);
const USUAL: &str = "gitlab.com";
const ENV: &str = "/usr/bin/env";
const WITHOUT_TOKENS: [&str; 6] = [
    "-u",
    "GITLAB_TOKEN",
    "-u",
    "GITLAB_ACCESS_TOKEN",
    "-u",
    "OAUTH_TOKEN",
];

struct Caller {
    glab: Program,
    from_the_terminal: Option<Program>,
    is_from_the_terminal: AtomicBool,
}

impl Caller {
    fn new(glab: Program) -> Self {
        Self {
            glab: glab.unattended(),
            from_the_terminal: None,
            is_from_the_terminal: AtomicBool::new(false),
        }
    }

    fn or_as_in_the_terminal(mut self, login_shell: &Path) -> Self {
        self.from_the_terminal = Some(self.glab.clone().as_in_the_terminal(login_shell));
        self
    }

    fn ask(&self, args: &[&str], patience: Duration) -> Result<Answer, Lack> {
        let terminal = self.from_the_terminal.as_ref();
        let is_from_there = self.is_from_the_terminal.load(Ordering::Relaxed);
        if let Some(glab) = terminal.filter(|_| is_from_there) {
            return Ok(glab.ask(args, patience)?);
        }
        let answer = self.glab.ask(args, patience)?;
        let wants_a_sign_in = !answer.is_good() && lack_of(&answer) == Lack::NoSignIn;
        let Some(glab) = terminal.filter(|_| wants_a_sign_in) else {
            return Ok(answer);
        };
        let second = glab.ask(args, patience)?;
        if second.is_good() {
            self.is_from_the_terminal.store(true, Ordering::Relaxed);
            return Ok(second);
        }
        Ok(answer)
    }
}

pub struct Lab {
    usual: Caller,
    without_tokens: Caller,
    signed_in: Mutex<HashSet<String>>,
    me: Mutex<HashMap<String, String>>,
}

#[derive(Deserialize)]
struct Me {
    username: String,
}

fn escaped(text: &str) -> String {
    let mut told = String::with_capacity(text.len());
    for byte in text.bytes() {
        if byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'.' | b'_' | b'~') {
            told.push(char::from(byte));
        } else {
            write!(told, "%{byte:02X}").ok();
        }
    }
    told
}

fn read<T: DeserializeOwned>(said: &[u8]) -> Result<T, Lack> {
    serde_json::from_slice(said).map_err(|error| not_understood(&error))
}

impl Lab {
    pub fn new(glab: Program) -> Self {
        let path = glab.path().to_string_lossy().into_owned();
        let without_tokens = Program::at(ENV).with(&WITHOUT_TOKENS).with(&[&path]);
        Self {
            usual: Caller::new(glab),
            without_tokens: Caller::new(without_tokens),
            signed_in: Mutex::default(),
            me: Mutex::default(),
        }
    }

    #[must_use]
    pub fn or_as_in_the_terminal(mut self, login_shell: &Path) -> Self {
        self.usual = self.usual.or_as_in_the_terminal(login_shell);
        self.without_tokens = self.without_tokens.or_as_in_the_terminal(login_shell);
        self
    }

    fn is_signed_in(&self, domain: &str) -> Result<bool, Lack> {
        let known = || {
            self.signed_in
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
        };
        if known().contains(domain) {
            return Ok(true);
        }
        let asks = ["auth", "status", "--hostname", domain];
        let is_signed_in = self.without_tokens.ask(&asks, SOON)?.is_good();
        if is_signed_in {
            known().insert(domain.to_owned());
        }
        Ok(is_signed_in)
    }

    fn ask(&self, domain: &str, args: &[&str], patience: Duration) -> Result<Answer, Lack> {
        if domain == USUAL {
            return self.usual.ask(args, patience);
        }
        match self.is_signed_in(domain)? {
            true => self.without_tokens.ask(args, patience),
            false => Err(Lack::NoSignIn),
        }
    }

    fn api(
        &self,
        repo: &Repo,
        (place, how): (&str, &[&str]),
        patience: Duration,
    ) -> Result<Answer, Lack> {
        let project = escaped(&repo.path);
        let place = match place {
            "" => format!("projects/{project}"),
            place => format!("projects/{project}/{place}"),
        };
        let mut args = vec!["api", "--hostname", &repo.domain];
        args.extend(how);
        args.push(&place);
        let answer = self.ask(&repo.domain, &args, patience)?;
        match answer.is_good() || (answer.is_cut && !answer.printed.is_empty()) {
            true => Ok(answer),
            false => Err(lack_of(&answer)),
        }
    }

    fn told(&self, repo: &Repo, place: &str) -> Result<Vec<u8>, Lack> {
        Ok(self.api(repo, (place, &[]), SOON)?.printed)
    }

    fn does(&self, repo: &Repo, place: &str, how: &[&str]) -> Result<Vec<u8>, Lack> {
        Ok(self.api(repo, (place, how), PATIENT)?.printed)
    }

    fn me(&self, repo: &Repo) -> Option<String> {
        let known = || self.me.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(me) = known().get(&repo.domain) {
            return Some(me.clone());
        }
        let asks = ["api", "--hostname", &repo.domain, "user"];
        let answer = self.ask(&repo.domain, &asks, SOON).ok();
        let answer = answer.filter(Answer::is_good)?;
        let login = named(&read::<Me>(&answer.printed).ok()?.username);
        if login.is_empty() {
            return None;
        }
        known().insert(repo.domain.clone(), login.clone());
        Some(login)
    }

    fn found(
        &self,
        repo: &Repo,
        branch: &str,
        is_known_here: &dyn Fn(&str) -> bool,
    ) -> Result<Vec<PrId>, Lack> {
        let place = format!(
            "merge_requests?source_branch={}&per_page=10",
            escaped(branch)
        );
        let mut found: Vec<told::Listed> = read(&self.told(repo, &place)?)?;
        found.retain(told::Listed::is_from_here);
        found.sort_by(|one, other| other.updated_at.cmp(&one.updated_at));
        let (open, over): (Vec<_>, Vec<_>) = found.into_iter().partition(told::Listed::is_open);
        if !open.is_empty() {
            return Ok(open.iter().map(|mr| repo.pr(mr.iid)).collect());
        }
        let ours = over.iter().find(|mr| is_known_here(&mr.sha));
        Ok(ours.map(|mr| repo.pr(mr.iid)).into_iter().collect())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_token_of_the_environment_goes_to_no_other_server() {
        let lab = Lab::new(Program::at("/opt/homebrew/bin/glab"));
        let words = |caller: &Caller| {
            let command = caller.glab.command(&["api"]);
            let args = command
                .get_args()
                .map(|arg| arg.to_string_lossy().into_owned());
            args.collect::<Vec<_>>().join(" ")
        };
        assert_eq!(words(&lab.usual), "api");
        assert_eq!(
            words(&lab.without_tokens),
            "-u GITLAB_TOKEN -u GITLAB_ACCESS_TOKEN -u OAUTH_TOKEN /opt/homebrew/bin/glab api"
        );
    }
}
