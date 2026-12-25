use ade_core::{Cost, Morning, Notice, Outcome, QueuedTask};
use ade_words::{self as say, figures};

use super::words::reason;
use crate::cockpit::Queued;

pub fn outcome(task: &QueuedTask, queued: &Queued) -> Option<Outcome> {
    queued.morning(task.id).map(|morning| morning.outcome)
}

pub fn result(task: &QueuedTask, queued: &Queued) -> String {
    let is_proven = outcome(task, queued) == Some(Outcome::Proven);
    match is_proven && task.reason.is_none() {
        true => say::queue::checked().to_owned(),
        false => reason(task, queued),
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

pub fn spent(cost: &Cost) -> (String, Option<String>) {
    let dollars = cost.dollars.filter(|dollars| *dollars >= 0.01);
    let dollars = dollars.map(|dollars| say::team::price(format!("{dollars:.2}")));
    (figures::left(cost.seconds), dollars)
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
                (ade_core::QueueStep::Failed, _) => night.failed += 1,
                (ade_core::QueueStep::Stopped, _) => night.stopped += 1,
                (ade_core::QueueStep::Skipped, _) => night.skipped += 1,
                (_, told) => {
                    night.done += 1;
                    night.checked += usize::from(told == Some(Outcome::Proven));
                }
            }
        }
        let is_begun = |step: ade_core::QueueStep| step.holds_its_folder();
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
        let first = say::queue::so_many_are_done(when, self.done, all, self.checked);
        let of = |many: usize, told: fn(usize) -> String| (many > 0).then(|| told(many));
        let rest = [
            of(self.failed, say::queue::some_failed),
            of(self.stopped, say::queue::some_stopped),
            of(self.skipped, say::queue::some_skipped),
            of(self.works, say::queue::some_still_work),
        ];
        let rest: Vec<String> = rest.into_iter().flatten().collect();
        match rest.is_empty() {
            true => first,
            false => format!("{first} {}.", say::capital(&rest.join(", "))),
        }
    }
}

#[cfg(test)]
mod tests {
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
            "Overnight 3 of 8 are done, 2 of them checked. \
             One failed, one stopped, one skipped, two still work."
        );
        assert_eq!(
            told(night, Tongue::Russian),
            "За ночь закончено 3 из 8, проверено 2. \
             Одна не вышла, одна остановлена, одна пропущена, две ещё идут."
        );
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
}
