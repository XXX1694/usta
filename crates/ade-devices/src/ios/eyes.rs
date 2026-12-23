use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::thread;
use std::time::{Duration, Instant};

use serde_json::Value;

use super::ui::read_page;
use super::{AXE_HINT, SLOW};
use crate::error::DeviceError;
use crate::kept::Kept;
use crate::program::Program;

const QUESTION: &str = "describe-ui";
const MOST_SERVES: usize = 4;
const WORTH_ONE_MORE: usize = 2;
const PATIENCE: Duration = Duration::from_secs(12);
const RESTS_AFTER: Duration = Duration::from_secs(30);
const MOST_LOSSES: u8 = 3;

pub(super) type Spot = (i32, i32);

struct Serve {
    kept: Kept,
    is_ready: bool,
}

#[derive(Default)]
struct Open {
    serves: Vec<Serve>,
    used: Option<Instant>,
    is_watched: bool,
    losses: u8,
}

pub(super) struct Eyes {
    axe: Option<Program>,
    udid: String,
    is_kept: bool,
    open: Arc<Mutex<Open>>,
}

fn locked(open: &Mutex<Open>) -> MutexGuard<'_, Open> {
    open.lock().unwrap_or_else(PoisonError::into_inner)
}

fn question(spot: Option<&Spot>) -> String {
    match spot {
        Some((x, y)) => format!("{QUESTION} --point {x},{y}\n"),
        None => format!("{QUESTION}\n"),
    }
}

fn answered(line: &str) -> Option<Value> {
    let mut answer = read_page(line).ok()?;
    let is_ours = answer["command"] == QUESTION && answer["didError"] != true;
    is_ours.then(|| answer["data"]["result"].take())
}

impl Serve {
    fn answer(&mut self) -> Result<String, DeviceError> {
        if !self.is_ready {
            self.kept.answer(PATIENCE)?;
            self.is_ready = true;
        }
        self.kept.answer(PATIENCE)
    }
}

impl Eyes {
    pub(super) fn of(axe: Option<Program>, udid: &str, is_kept: bool) -> Self {
        Self {
            axe,
            udid: udid.to_owned(),
            is_kept,
            open: Arc::default(),
        }
    }

    fn axe(&self) -> Result<&Program, DeviceError> {
        self.axe
            .as_ref()
            .ok_or_else(|| DeviceError::missing("axe", AXE_HINT))
    }

    pub(super) fn page(&self) -> Result<Value, DeviceError> {
        let kept = self.asked(&[None]).and_then(|mut answers| answers.pop()?);
        if let Some(page) = kept.filter(|page| !page.is_null()) {
            return Ok(page);
        }
        let words = [QUESTION, "--udid", self.udid.as_str()];
        read_page(&self.axe()?.text(&words, SLOW)?)
    }

    pub(super) fn at(&self, spots: &[Spot]) -> Result<Vec<Value>, DeviceError> {
        let asked: Vec<Option<&Spot>> = spots.iter().map(Some).collect();
        if let Some(answers) = self.asked(&asked) {
            return Ok(answers.into_iter().map(Option::unwrap_or_default).collect());
        }
        let questions: String = spots.iter().map(|spot| question(Some(spot))).collect();
        let words = ["serve", "--udid", self.udid.as_str()];
        let said = self.axe()?.fed(&words, &questions, SLOW)?;
        let answers = said.lines().filter(|line| line.contains(QUESTION));
        Ok(answers
            .map(|line| answered(line).unwrap_or_default())
            .collect())
    }

    fn asked(&self, spots: &[Option<&Spot>]) -> Option<Vec<Option<Value>>> {
        let axe = self.axe.as_ref().filter(|_| self.is_kept)?;
        let mut open = locked(&self.open);
        if open.losses >= MOST_LOSSES {
            return None;
        }
        for _ in 0..2 {
            let was_open = !open.serves.is_empty();
            match self.shared_out(axe, &mut open.serves, spots) {
                Ok(answers) => {
                    open.losses = 0;
                    self.rests_later(&mut open);
                    return Some(answers);
                }
                Err(error) => {
                    tracing::debug!(%error, "a kept axe serve gave no answer");
                    open.serves.clear();
                    if !was_open {
                        break;
                    }
                }
            }
        }
        open.losses += 1;
        if open.losses == MOST_LOSSES {
            tracing::info!("axe serve does not stay, Usta starts axe for every reading");
        }
        None
    }

    fn shared_out(
        &self,
        axe: &Program,
        serves: &mut Vec<Serve>,
        spots: &[Option<&Spot>],
    ) -> Result<Vec<Option<Value>>, DeviceError> {
        let wanted = spots.len().div_ceil(WORTH_ONE_MORE).min(MOST_SERVES);
        while serves.len() < wanted {
            serves.push(Serve {
                kept: Kept::start(axe.command(&["serve", "--udid", &self.udid]))?,
                is_ready: false,
            });
        }
        for (turn, serve) in serves.iter_mut().take(wanted).enumerate() {
            let mine = spots.iter().skip(turn).step_by(wanted);
            let questions: String = mine.map(|spot| question(*spot)).collect();
            serve.kept.tell(questions.as_bytes())?;
        }
        (0..spots.len())
            .map(|at| Ok(answered(&serves[at % wanted].answer()?)))
            .collect()
    }

    fn rests_later(&self, open: &mut Open) {
        open.used = Some(Instant::now());
        if std::mem::replace(&mut open.is_watched, true) {
            return;
        }
        let watched = Arc::downgrade(&self.open);
        thread::spawn(move || {
            loop {
                thread::sleep(RESTS_AFTER);
                let Some(open) = watched.upgrade() else {
                    return;
                };
                let mut open = locked(&open);
                if open.used.is_none_or(|used| used.elapsed() >= RESTS_AFTER) {
                    open.serves.clear();
                    open.is_watched = false;
                    return;
                }
            }
        });
    }
}
