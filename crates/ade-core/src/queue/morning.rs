use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use super::{PlanSpent, QueueReason, QueueRun, QueueStep, QueuedTask, Stretch, TaskCheck};
use crate::ids::QueueTaskId;
use crate::phone::PhoneLack;
use crate::proof::{Proof, Tone};

const LONGEST_FINDING: usize = 400;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Outcome {
    WaitsForYou,
    Failed,
    NotProven,
    Proven,
    Stopped,
    Skipped,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "what", content = "of", rename_all = "snake_case")]
pub enum Notice {
    NoChecksChosen,
    ChecksDidNotRun,
    PrivateFiles(Vec<String>),
    AsksAtTheEnd,
    WentOnAfterAFall,
    SharedItsFolder,
    WithoutAPhone(PhoneLack),
    LeftACommand,
    NoOwnBase,
    ChangedNothing(Option<String>),
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Cost {
    pub seconds: u64,
    #[serde(default)]
    pub dollars: Option<f64>,
    #[serde(default)]
    pub five_hour: PlanSpent,
    #[serde(default)]
    pub weekly: PlanSpent,
    #[serde(default)]
    pub was_alone: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Morning {
    pub task: QueueTaskId,
    pub outcome: Outcome,
    #[serde(default)]
    pub reason: Option<QueueReason>,
    #[serde(default)]
    pub proof: Option<Proof>,
    #[serde(default)]
    pub notices: Vec<Notice>,
    #[serde(default)]
    pub cost: Cost,
    #[serde(default)]
    pub stretches: Vec<Stretch>,
    pub made_at: DateTime<Utc>,
}

pub struct Facts<'a> {
    pub runs: &'a [QueueRun],
    pub proofs: Vec<Proof>,
    pub private_files: Vec<String>,
    pub was_alone: bool,
    pub without_a_phone: Option<PhoneLack>,
    pub left_a_command: bool,
    pub without_a_base: bool,
    pub changed_nothing: bool,
    pub said: Option<String>,
}

fn cost_of(runs: &[QueueRun], was_alone: bool, now: DateTime<Utc>) -> Cost {
    let lasted = runs
        .iter()
        .map(|run| run.ended_at.unwrap_or(now) - run.began_at);
    let seconds: i64 = lasted.map(|it| it.num_seconds().max(0)).sum();
    let dollars: Vec<f64> = runs.iter().filter_map(|run| run.dollars).collect();
    let from = |of: fn(&QueueRun) -> PlanSpent| runs.iter().find_map(|run| of(run).from);
    let to = |of: fn(&QueueRun) -> PlanSpent| runs.iter().rev().find_map(|run| of(run).to);
    let whole = |of: fn(&QueueRun) -> PlanSpent| PlanSpent {
        from: from(of),
        to: to(of),
    };
    Cost {
        seconds: seconds.unsigned_abs(),
        dollars: (!dollars.is_empty()).then(|| dollars.iter().sum()),
        five_hour: whole(|run| run.five_hour),
        weekly: whole(|run| run.weekly),
        was_alone,
    }
}

fn first_words(said: &str) -> Option<String> {
    let bare = |line: &str| {
        let line = line.trim().trim_start_matches(['#', '>', '-', '*', ' ']);
        line.replace("**", "").replace('`', "")
    };
    let mut lines = said.lines().map(bare);
    let first = lines.find(|line| line.chars().any(char::is_alphanumeric))?;
    Some(first.chars().take(LONGEST_FINDING).collect())
}

fn outcome_of(task: &QueuedTask, proof: Option<&Proof>) -> Outcome {
    let has_proof = proof.is_some_and(|proof| {
        let mut checks = proof.checks.iter().chain(&proof.ran);
        checks.any(|check| check.tone() == Tone::Proven)
    });
    match task.step {
        QueueStep::Failed => Outcome::Failed,
        QueueStep::Stopped => Outcome::Stopped,
        QueueStep::Skipped => Outcome::Skipped,
        QueueStep::Done if has_proof => Outcome::Proven,
        QueueStep::Done => Outcome::NotProven,
        QueueStep::Waiting
        | QueueStep::Preparing
        | QueueStep::Starting
        | QueueStep::Working
        | QueueStep::Asked
        | QueueStep::Limited
        | QueueStep::Checking => Outcome::WaitsForYou,
    }
}

impl Morning {
    pub fn of(task: &QueuedTask, facts: Facts<'_>, now: DateTime<Utc>) -> Self {
        let proof = Proof::joined(facts.proofs);
        let mut notices = Vec::new();
        if task.check == TaskCheck::None {
            notices.push(Notice::NoChecksChosen);
        }
        if matches!(task.reason, Some(QueueReason::ChecksNotRun(_))) {
            notices.push(Notice::ChecksDidNotRun);
        }
        if !facts.private_files.is_empty() {
            notices.push(Notice::PrivateFiles(facts.private_files));
        }
        if task.reason == Some(QueueReason::AsksInWords) {
            notices.push(Notice::AsksAtTheEnd);
        }
        if task.mended {
            notices.push(Notice::WentOnAfterAFall);
        }
        if facts.left_a_command {
            notices.push(Notice::LeftACommand);
        }
        if facts.without_a_base {
            notices.push(Notice::NoOwnBase);
        }
        if facts.changed_nothing && task.step == QueueStep::Done {
            let said = facts.said.as_deref().and_then(first_words);
            notices.push(Notice::ChangedNothing(said));
        }
        if proof.as_ref().is_some_and(|proof| proof.shared) {
            notices.push(Notice::SharedItsFolder);
        }
        notices.extend(facts.without_a_phone.map(Notice::WithoutAPhone));
        Self {
            task: task.id,
            outcome: outcome_of(task, proof.as_ref()),
            reason: task.reason.clone(),
            notices,
            cost: cost_of(facts.runs, facts.was_alone, now),
            stretches: facts.runs.iter().map(|run| run.stretch(now)).collect(),
            proof,
            made_at: now,
        }
    }

    pub fn left_only_words(&self) -> bool {
        let changed_nothing = |notice: &Notice| matches!(notice, Notice::ChangedNothing(_));
        let has_no_changes = self.notices.iter().any(changed_nothing);
        let is_worth_a_look = |notice: &Notice| {
            matches!(
                notice,
                Notice::PrivateFiles(_) | Notice::AsksAtTheEnd | Notice::LeftACommand
            )
        };
        has_no_changes && !self.notices.iter().any(is_worth_a_look)
    }

    pub fn in_order(mut all: Vec<Self>) -> Vec<Self> {
        all.sort_by_key(|morning| (morning.outcome, morning.made_at));
        all
    }
}

#[cfg(test)]
mod tests {
    use chrono::TimeDelta;

    use super::*;
    use crate::ids::{ProjectId, SessionId};
    use crate::proof::ProvenCheck;
    use crate::queue::{QueueDraft, RunWhy};
    use crate::time;

    fn done() -> QueuedTask {
        let draft = QueueDraft::new(ProjectId::new(), "Fix the rounding");
        let mut task = QueuedTask::new(draft, 0, time::now());
        task.step = QueueStep::Done;
        task
    }

    fn proof(passed: bool, is_outdated: bool) -> Proof {
        let now = time::now();
        let mut proof = Proof::begins(SessionId::new(), "Fix the rounding", now);
        proof.checks.push(ProvenCheck {
            name: "tests".to_owned(),
            command: "make test".to_owned(),
            passed,
            ended: None,
            at: now,
            started_at: now,
            is_outdated,
            is_from_earlier: false,
            suites: Vec::new(),
            is_part: false,
        });
        proof
    }

    fn with(proofs: Vec<Proof>) -> Facts<'static> {
        Facts {
            runs: &[],
            proofs,
            private_files: Vec::new(),
            was_alone: true,
            without_a_phone: None,
            left_a_command: false,
            without_a_base: false,
            changed_nothing: false,
            said: None,
        }
    }

    #[test]
    fn done_is_said_only_with_a_check_that_still_holds() {
        let now = time::now();
        for (proofs, outcome) in [
            (vec![proof(true, false)], Outcome::Proven),
            (vec![proof(true, true)], Outcome::NotProven),
            (vec![proof(false, false)], Outcome::NotProven),
            (Vec::new(), Outcome::NotProven),
        ] {
            assert_eq!(Morning::of(&done(), with(proofs), now).outcome, outcome);
        }
    }

    #[test]
    fn what_needs_a_look_is_named_and_what_was_spent_is_summed() {
        let (mut task, now) = (done(), time::now());
        (task.mended, task.reason) = (true, Some(QueueReason::AsksInWords));
        let run = |number, dollars, from, to| QueueRun {
            ended_at: Some(now),
            dollars: Some(dollars),
            five_hour: PlanSpent { from, to },
            ..QueueRun::begins(
                task.id,
                number,
                SessionId::new(),
                RunWhy::First,
                now - TimeDelta::minutes(5),
            )
        };
        let runs = [
            run(1, 0.5, Some(10), Some(14)),
            run(2, 0.25, Some(14), Some(20)),
        ];
        let facts = Facts {
            runs: &runs,
            private_files: vec![".env".to_owned()],
            ..with(Vec::new())
        };
        let morning = Morning::of(&task, facts, now);
        assert_eq!(
            morning.notices,
            [
                Notice::NoChecksChosen,
                Notice::PrivateFiles(vec![".env".to_owned()]),
                Notice::AsksAtTheEnd,
                Notice::WentOnAfterAFall,
            ]
        );
        assert_eq!(morning.cost.seconds, 600);
        let lasted = morning.stretches.iter();
        let lasted: Vec<_> = lasted.map(|it| it.ended_at - it.began_at).collect();
        assert_eq!(lasted, [TimeDelta::minutes(5); 2]);
        assert_eq!(morning.cost.dollars, Some(0.75));
        assert_eq!(
            morning.cost.five_hour,
            PlanSpent {
                from: Some(10),
                to: Some(20)
            }
        );
    }

    #[test]
    fn who_changed_nothing_leaves_what_it_said() {
        let now = time::now();
        let facts = || Facts {
            changed_nothing: true,
            said: Some("\n## **Two packages** have `known` holes.\nThe rest is fresh.".to_owned()),
            ..with(Vec::new())
        };
        let morning = Morning::of(&done(), facts(), now);
        let said = Some("Two packages have known holes.".to_owned());
        assert!(morning.notices.contains(&Notice::ChangedNothing(said)));
        assert!(morning.left_only_words());
        let mut asks = done();
        asks.reason = Some(QueueReason::AsksInWords);
        assert!(
            !Morning::of(&asks, facts(), now).left_only_words(),
            "it asks"
        );
        let changed = Morning::of(&done(), with(vec![proof(true, false)]), now);
        assert!(!changed.left_only_words());
    }

    #[test]
    fn what_waits_for_the_person_comes_first() {
        let now = time::now();
        let in_step = |step| {
            let mut task = done();
            task.step = step;
            Morning::of(&task, with(vec![proof(true, false)]), now)
        };
        let steps = [
            QueueStep::Skipped,
            QueueStep::Done,
            QueueStep::Stopped,
            QueueStep::Failed,
            QueueStep::Asked,
        ];
        let all = Morning::in_order(steps.map(in_step).into());
        let order: Vec<Outcome> = all.into_iter().map(|it| it.outcome).collect();
        assert_eq!(
            order,
            [
                Outcome::WaitsForYou,
                Outcome::Failed,
                Outcome::Proven,
                Outcome::Stopped,
                Outcome::Skipped,
            ]
        );
    }
}
