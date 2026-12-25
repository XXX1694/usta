use ade_core::{Cost, Morning, Notice, Outcome, QueueStep, QueuedTask};
use ade_words::{self as say, figures};

use super::words::reason;
use crate::closed::Part;
use crate::cockpit::Queued;
use crate::phone;

const LEAST_TOLD: f64 = 0.01;

pub fn outcome(task: &QueuedTask, queued: &Queued) -> Option<Outcome> {
    queued.morning(task.id).map(|morning| morning.outcome)
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Ended {
    pub result: String,
    pub more: Option<String>,
}

fn in_two(told: String) -> Ended {
    match told.split_once(". ") {
        Some((result, more)) => Ended {
            result: format!("{result}."),
            more: Some(more.to_owned()),
        },
        None => Ended {
            result: told,
            more: None,
        },
    }
}

fn changed_nothing(morning: &Morning) -> bool {
    let proof = morning.proof.as_ref();
    proof.is_some_and(|proof| proof.changes.is_empty())
}

fn finding(morning: &Morning) -> Option<String> {
    let said = morning.proof.as_ref()?.said.as_deref()?;
    let bare = |line: &str| {
        let line = line.trim().trim_start_matches(['#', '>', '-', '*', ' ']);
        line.replace("**", "").replace('`', "")
    };
    let mut lines = said.lines().map(bare);
    let first = lines.find(|line| line.chars().any(char::is_alphanumeric))?;
    Some(say::queue::agent_says(first))
}

pub fn ended(task: &QueuedTask, queued: &Queued) -> Ended {
    let is_done = task.step == QueueStep::Done && task.reason.is_none();
    let known = queued.morning(task.id).filter(|_| is_done);
    let known = known.map(|morning| &**morning);
    let evidence = known.and_then(|morning| morning.proof.as_ref()?.evidence());
    match (evidence, known.map(|morning| morning.outcome)) {
        (Some(evidence), _) => in_two(evidence.line),
        (None, Some(Outcome::Proven)) => Ended {
            result: say::queue::checked().to_owned(),
            more: None,
        },
        (None, Some(Outcome::NotProven)) if known.is_some_and(changed_nothing) => Ended {
            result: say::queue::changed_nothing().to_owned(),
            more: known.and_then(finding),
        },
        (None, _) => Ended {
            result: reason(task, queued),
            more: None,
        },
    }
}

pub fn notice(morning: Option<&Morning>, went_on: u32) -> Option<String> {
    let Some(morning) = morning else {
        return Some(say::queue::putting_together().to_owned());
    };
    let of = |notice: &Notice| match notice {
        Notice::PrivateFiles(files) => {
            Some((0, say::queue::holds_a_secret(files.first()?.as_str())))
        }
        Notice::ChecksDidNotRun | Notice::NoChecksChosen | Notice::AsksAtTheEnd => None,
        Notice::WithoutAPhone(lack) => Part::Phone
            .is_open()
            .then(|| (4, say::phone::was_without(phone::why(lack)))),
        Notice::LeftACommand => Some((1, say::queue::left_a_command().to_owned())),
        Notice::WentOnAfterAFall => Some((2, say::queue::went_on_after_a_fall().to_owned())),
        Notice::SharedItsFolder => Some((3, say::queue::shared_its_folder().to_owned())),
    };
    let after_a_limit =
        (went_on > 0).then(|| (1, say::queue::went_on_after_the_limit(went_on as usize)));
    let changes = matches!(morning.outcome, Outcome::Failed | Outcome::Stopped);
    let kept = morning.proof.as_ref().filter(|_| changes);
    let kept = kept.is_some_and(|proof| !proof.changes.is_empty());
    let kept = kept.then(|| (4, say::queue::changes_are_kept().to_owned()));
    let all = morning.notices.iter().filter_map(of);
    let first = all.chain(after_a_limit).chain(kept).min_by_key(|it| it.0);
    first.map(|(_, told)| told)
}

pub fn holds_a_secret(morning: Option<&Morning>) -> bool {
    let mut notices = morning.into_iter().flat_map(|morning| &morning.notices);
    notices.any(|notice| matches!(notice, Notice::PrivateFiles(files) if !files.is_empty()))
}

fn dollars(cost: &Cost) -> Option<f64> {
    cost.dollars.filter(|dollars| *dollars >= LEAST_TOLD)
}

fn written(dollars: f64) -> String {
    format!("{dollars:.2}").replace('.', say::units::decimal_point())
}

pub fn spent(cost: &Cost) -> (Option<String>, Option<String>) {
    let dollars = dollars(cost).map(|dollars| say::queue::about_dollars(written(dollars)));
    let lasted = (cost.seconds > 0).then(|| figures::left(cost.seconds));
    (lasted, dollars)
}

pub fn spent_meanwhile(lasted: String, queued: &Queued) -> String {
    let mornings = queued.unseen().filter_map(|task| queued.morning(task.id));
    let spent: f64 = mornings.filter_map(|morning| dollars(&morning.cost)).sum();
    match spent >= LEAST_TOLD {
        true => say::queue::away_and_spent(lasted, written(spent)),
        false => lasted,
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum When {
    Overnight,
    Away,
    Lately,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Night {
    pub done: usize,
    pub checked: usize,
    pub failed: usize,
    pub stopped: usize,
    pub skipped: usize,
    pub works: usize,
}

impl Night {
    pub fn of(queued: &Queued) -> Option<Self> {
        let mut night = Self::default();
        for task in queued.unseen() {
            match (task.step, outcome(task, queued)) {
                (QueueStep::Failed, _) => night.failed += 1,
                (QueueStep::Stopped, _) => night.stopped += 1,
                (QueueStep::Skipped, _) => night.skipped += 1,
                (_, told) => {
                    night.done += 1;
                    night.checked += usize::from(told == Some(Outcome::Proven));
                }
            }
        }
        let is_begun = |step: QueueStep| step.holds_its_folder();
        night.works = queued.not_over().filter(|task| is_begun(task.step)).count();
        (night.over() > 0).then_some(night)
    }

    fn over(self) -> usize {
        self.done + self.failed + self.stopped + self.skipped
    }

    pub fn told(self, when: When) -> String {
        let when = match when {
            When::Overnight => say::queue::overnight(),
            When::Away => say::queue::while_away(),
            When::Lately => say::queue::lately(),
        };
        let all = self.over() + self.works;
        if self.checked == all {
            return say::queue::all_are_good(when, all);
        }
        match (self.done, self.checked) {
            (0, _) => say::queue::nothing_is_done(when),
            (done, 0) => say::queue::so_many_are_done(when, done, all),
            (done, checked) => say::queue::so_many_are_checked(when, done, all, checked),
        }
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use ade_core::{
        BusEvent, ProjectId, Proof, ProvenChange, ProvenCheck, QueueDraft, SessionId, time,
    };
    use ade_words::{Tongue, said_in};

    use super::*;

    #[test]
    fn a_night_is_told_in_one_sentence() {
        let night = Night {
            done: 3,
            checked: 2,
            failed: 1,
            stopped: 1,
            skipped: 1,
            works: 2,
        };
        let told = |night: Night, tongue| said_in(tongue, || night.told(When::Overnight));
        assert_eq!(
            told(night, Tongue::English),
            "Overnight 3 of 8 are done, 2 checked."
        );
        assert_eq!(
            told(night, Tongue::Russian),
            "За ночь готово 3 из 8, проверено 2."
        );
        let unchecked = Night {
            checked: 0,
            ..night
        };
        assert_eq!(told(unchecked, Tongue::Russian), "За ночь готово 3 из 8.");
        let bad = Night {
            failed: 2,
            ..Night::default()
        };
        assert_eq!(told(bad, Tongue::English), "Overnight nothing got done.");
        assert_eq!(told(bad, Tongue::Russian), "За ночь ничего не закончено.");
        let good = Night {
            done: 8,
            checked: 8,
            ..Night::default()
        };
        assert_eq!(
            told(good, Tongue::English),
            "Overnight all 8 are done and checked."
        );
        assert_eq!(
            told(good, Tongue::Russian),
            "За ночь закончены и проверены все 8."
        );
    }

    #[test]
    fn a_price_is_short_and_says_that_it_is_about() {
        let cost = Cost {
            seconds: 54 * 60,
            dollars: Some(2.8),
            ..Cost::default()
        };
        let told = |tongue| said_in(tongue, || spent(&cost).1.unwrap());
        assert_eq!(told(Tongue::English), "≈ $2.80");
        assert_eq!(told(Tongue::Russian), "≈ $2,80");
        assert_eq!(spent(&Cost::default()), (None, None));
    }

    #[test]
    fn a_finished_task_says_what_was_checked_and_when_that_is_old() {
        let now = time::now();
        let draft = QueueDraft::new(ProjectId::new(), "Trip export");
        let mut task = QueuedTask::new(draft, 0, now);
        task.step = QueueStep::Done;
        let mut proof = Proof::begins(SessionId::new(), "Trip export", now);
        proof.changes = vec![ProvenChange {
            path: "src/export.rs".to_owned(),
            added: 4,
            removed: 1,
        }];
        let told = |proof: &Proof, outcome| {
            let mut queued = Queued::default();
            queued.takes(Arc::new(task.clone()));
            let morning = Morning {
                task: task.id,
                outcome,
                reason: None,
                proof: Some(proof.clone()),
                notices: Vec::new(),
                cost: Cost::default(),
                made_at: now,
            };
            queued.hears(&BusEvent::QueueMorning(Arc::new(morning)));
            said_in(Tongue::English, || ended(&task, &queued))
        };
        assert_eq!(
            told(&proof, Outcome::NotProven),
            Ended {
                result: "Not checked.".to_owned(),
                more: Some("Nothing ran after the last change.".to_owned()),
            }
        );
        proof.checks = vec![ProvenCheck {
            name: "tests".to_owned(),
            command: "make test".to_owned(),
            passed: true,
            ended: None,
            at: now,
            started_at: now,
            is_outdated: false,
            is_from_earlier: false,
            is_part: false,
            suites: Vec::new(),
        }];
        assert_eq!(told(&proof, Outcome::Proven).result, "Tests passed.");
        proof.checks[0].is_outdated = true;
        let old = told(&proof, Outcome::NotProven).result;
        assert!(old.starts_with("Not checked since"), "{old}");
    }
}
