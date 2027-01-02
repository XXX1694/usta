use std::sync::Arc;

use ade_core::{
    Cost, Morning, Notice, Outcome, Proof, QueueStep, QueuedTask, TaskCheck, Tone, WhichChecks,
};
use ade_words::{self as say, figures};

use super::words::reason;
use crate::closed::Part;
use crate::cockpit::{CockpitState, Queued};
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

fn told_by(proof: &Proof) -> Option<Ended> {
    let evidence = proof.evidence()?;
    let may_be_the_agents = matches!(evidence.tone, Tone::Proven | Tone::Open);
    let told = in_two(evidence.line);
    let which = proof.which_hold();
    let which = which.filter(|_| may_be_the_agents && proof.was_checked_by_the_agent_alone());
    let result = match which {
        Some(WhichChecks::Tests) => say::queue::claude_ran_the_tests().to_owned(),
        Some(_) => say::queue::claude_ran_the_checks().to_owned(),
        None => return Some(told),
    };
    Some(Ended { result, ..told })
}

fn finding(morning: &Morning) -> Option<Option<String>> {
    let mut found = morning.notices.iter().filter_map(|notice| match notice {
        Notice::ChangedNothing(said) => Some(said.as_deref().map(say::queue::agent_says)),
        _ => None,
    });
    found.next()
}

fn chosen_checks_are_missing(task: &QueuedTask, morning: &Morning) -> bool {
    let proof = morning.proof.as_ref();
    let has_work = proof.is_some_and(|proof| !proof.changes.is_empty() && proof.checks.is_empty());
    task.check == TaskCheck::Project && has_work
}

pub fn ended(task: &QueuedTask, state: &CockpitState) -> Ended {
    let queued = state.queue();
    let is_done = task.step == QueueStep::Done && task.reason.is_none();
    let known = queued.morning(task.id).filter(|_| is_done);
    let known = known.map(|morning| &**morning);
    let told = known.and_then(|morning| told_by(morning.proof.as_ref()?));
    let is_missing = known.is_some_and(|morning| chosen_checks_are_missing(task, morning));
    let told = told.map(|told| match is_missing {
        true => Ended {
            more: Some(say::queue::project_checks_are_not_set_up().to_owned()),
            ..told
        },
        false => told,
    });
    match (told, known.map(|morning| morning.outcome)) {
        (Some(told), _) => told,
        (None, Some(Outcome::Proven)) => Ended {
            result: say::queue::checked().to_owned(),
            more: None,
        },
        (None, Some(Outcome::NotProven)) if known.and_then(finding).is_some() => Ended {
            result: say::queue::changed_nothing().to_owned(),
            more: known.and_then(finding).flatten(),
        },
        (None, _) => Ended {
            result: reason(task, state),
            more: None,
        },
    }
}

pub fn notice(morning: Option<&Morning>, went_on: u32) -> Option<String> {
    let Some(morning) = morning else {
        return Some(say::queue::putting_together().to_owned());
    };
    let of = |notice: &Notice| match notice {
        Notice::PrivateFiles(_) => Some((0, say::queue::holds_a_secret(secret(Some(morning))?))),
        Notice::ChecksDidNotRun
        | Notice::NoChecksChosen
        | Notice::AsksAtTheEnd
        | Notice::ChangedNothing(_) => None,
        Notice::WithoutAPhone(lack) => Part::Phone
            .is_open()
            .then(|| (4, say::phone::was_without(phone::why(lack)))),
        Notice::LeftACommand => Some((1, say::queue::left_a_command().to_owned())),
        Notice::NoOwnBase => Some((1, say::queue::no_own_base().to_owned())),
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

pub fn secret(morning: Option<&Morning>) -> Option<&str> {
    let mut notices = morning.into_iter().flat_map(|morning| &morning.notices);
    notices.find_map(|notice| match notice {
        Notice::PrivateFiles(files) => files.first().map(String::as_str),
        _ => None,
    })
}

fn dollars(cost: &Cost) -> Option<f64> {
    cost.dollars.filter(|dollars| *dollars >= LEAST_TOLD)
}

pub(crate) fn written(dollars: f64) -> String {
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
        Self::of_with(queued, |_| false)
    }

    pub fn of_with(
        queued: &Queued,
        is_changed_since: impl Fn(&QueuedTask) -> bool,
    ) -> Option<Self> {
        Self::counted(queued.unseen(), queued, is_changed_since)
    }

    pub fn counted<'a>(
        over: impl Iterator<Item = &'a Arc<QueuedTask>>,
        queued: &Queued,
        is_changed_since: impl Fn(&QueuedTask) -> bool,
    ) -> Option<Self> {
        let mut night = Self::default();
        let by_the_agent = |task: &QueuedTask| {
            let proof = queued
                .morning(task.id)
                .and_then(|known| known.proof.as_ref());
            proof.is_some_and(Proof::was_checked_by_the_agent_alone)
        };
        for task in over {
            match (task.step, outcome(task, queued)) {
                (QueueStep::Failed, _) => night.failed += 1,
                (QueueStep::Stopped, _) => night.stopped += 1,
                (QueueStep::Skipped, _) => night.skipped += 1,
                (_, told) => {
                    night.done += 1;
                    let is_checked = told == Some(Outcome::Proven)
                        && !by_the_agent(task)
                        && !is_changed_since(task);
                    night.checked += usize::from(is_checked);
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

    pub fn all(self) -> usize {
        self.over() + self.works
    }

    pub fn told(self, when: When) -> String {
        let when = match when {
            When::Overnight => say::queue::overnight(),
            When::Away => say::queue::while_away(),
            When::Lately => say::queue::lately(),
        };
        let all = self.all();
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
    use ade_core::{BusEvent, ProjectId, ProvenChange, ProvenCheck, QueueDraft, SessionId, time};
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
            "За ночь все 8 задач готовы и проверены."
        );
        let only = Night {
            done: 1,
            checked: 1,
            ..Night::default()
        };
        assert_eq!(
            told(only, Tongue::Russian),
            "За ночь 1 задача готова и проверена."
        );
        assert_eq!(
            told(only, Tongue::English),
            "Overnight 1 is done and checked."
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
        let told_of = |task: &QueuedTask, proof: &Proof, outcome| {
            let mut queued = CockpitState::after([BusEvent::QueueTask(Arc::new(task.clone()))]);
            let morning = Morning {
                task: task.id,
                outcome,
                reason: None,
                proof: Some(proof.clone()),
                notices: Vec::new(),
                cost: Cost::default(),
                stretches: Vec::new(),
                made_at: now,
            };
            queued.apply(&BusEvent::QueueMorning(Arc::new(morning)), &mut Vec::new());
            said_in(Tongue::English, || ended(task, &queued))
        };
        let told = |proof: &Proof, outcome| told_of(&task, proof, outcome);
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
        let mut by_claude = proof.clone();
        by_claude.ran = std::mem::take(&mut by_claude.checks);
        by_claude.ran[0].name = String::new();
        by_claude.ran[0].command = "cargo test".to_owned();
        let told_of_claude = told(&by_claude, Outcome::Proven);
        assert_eq!(told_of_claude.result, "Claude ran the tests.");
        assert!(told_of_claude.more.is_some(), "and what came after");
        let mut by_the_project = task.clone();
        by_the_project.check = TaskCheck::Project;
        assert_eq!(
            told_of(&by_the_project, &by_claude, Outcome::Proven),
            Ended {
                result: "Claude ran the tests.".to_owned(),
                more: Some("The project has no checks of its own.".to_owned()),
            }
        );
        let ran = told_of(&by_the_project, &proof, Outcome::Proven);
        assert_eq!(ran, told(&proof, Outcome::Proven), "they are there and ran");
        proof.checks[0].is_outdated = true;
        let old = told(&proof, Outcome::NotProven).result;
        assert!(old.starts_with("Not checked since"), "{old}");
    }
}
