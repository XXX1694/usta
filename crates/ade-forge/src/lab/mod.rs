mod door;
mod issues;
mod talk;
mod told;
mod write;
mod wrong;

use std::fmt::Write as _;
use std::path::Path;
use std::sync::OnceLock;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use ade_core::forge::{PrId, Repo, named};
use ade_core::lack::Lack;
use ade_core::program::{Answer, Program};
use serde::Deserialize;
use serde::de::DeserializeOwned;

use wrong::lack_of;

const SOON: Duration = Duration::from_secs(20);
const PATIENT: Duration = Duration::from_secs(60);

pub struct Lab {
    glab: Program,
    from_the_terminal: Option<Program>,
    is_from_the_terminal: AtomicBool,
    me: OnceLock<String>,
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

fn not_understood(error: &serde_json::Error) -> Lack {
    crate::hub::not_understood(error)
}

fn read<T: DeserializeOwned>(said: &[u8]) -> Result<T, Lack> {
    serde_json::from_slice(said).map_err(|error| not_understood(&error))
}

impl Lab {
    pub fn new(glab: Program) -> Self {
        Self {
            glab: glab.unattended(),
            from_the_terminal: None,
            is_from_the_terminal: AtomicBool::new(false),
            me: OnceLock::new(),
        }
    }

    #[must_use]
    pub fn or_as_in_the_terminal(mut self, login_shell: &Path) -> Self {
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
        let answer = self.ask(&args, patience)?;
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

    fn me(&self, repo: &Repo) -> Option<&str> {
        if self.me.get().is_none() {
            let asks = ["api", "--hostname", &repo.domain, "user"];
            let answer = self.ask(&asks, SOON).ok().filter(Answer::is_good)?;
            let login = named(&read::<Me>(&answer.printed).ok()?.username);
            if !login.is_empty() {
                return Some(self.me.get_or_init(|| login));
            }
        }
        self.me.get().map(String::as_str)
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
