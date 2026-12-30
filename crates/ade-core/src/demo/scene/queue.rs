use chrono::{DateTime, NaiveTime, TimeDelta, Timelike, Utc, Weekday};
use uuid::Uuid;

use super::beat::{Role, project_id, session_id};
use super::cast::{ATLAS, HARBOR, LEDGER, PULSE, TIDE_CLI};
use super::tongue::in_the_tongue;
use super::{others, rested, sign_in, splits};
use crate::bus::BusEvent;
use crate::ids::{QueueTaskId, RoutineId};
use crate::proof::{Proof, ProvenChange, ProvenCheck};
use crate::queue::{
    AfterRule, Cost, Morning, Notice, Outcome, QueueDraft, QueueReason, QueueRules, QueueStep,
    QueuedTask, Routine, RoutineDays, RoutineDraft, Stretch, TaskAfter,
};

const TASKS: u32 = 700;
const MINUTE: u32 = 60;
const HOUR: u32 = 60 * MINUTE;
pub(super) const NIGHT: u32 = 8 * HOUR + 40 * MINUTE;

pub(super) const AT_WORK: [&Role; 2] = [&splits::ROLE, &others::PAYMENTS];
pub(super) const AFTER_THE_NIGHT: [&Role; 7] = [
    &splits::ROLE,
    &sign_in::ASKING,
    &rested::READY,
    &others::RATE_LIMITS,
    &others::RINGS,
    &rested::RED_AT_THE_END,
    &others::COMPLETIONS,
];

pub(super) struct Task {
    pub(super) project: usize,
    pub(super) text: &'static str,
    pub(super) step: QueueStep,
    pub(super) session: Option<&'static Role>,
}

impl Task {
    pub(super) const fn waits(project: usize, text: &'static str) -> Self {
        Self {
            project,
            text,
            step: QueueStep::Waiting,
            session: None,
        }
    }

    pub(super) const fn of(session: &'static Role, step: QueueStep) -> Self {
        Self {
            project: session.project,
            text: session.title,
            step,
            session: Some(session),
        }
    }
}

const EVENING: [Task; 7] = [
    Task::of(&splits::ROLE, QueueStep::Working),
    Task::waits(HARBOR, "Receipts for expenses"),
    Task::waits(HARBOR, "Cover the split sheet with tests"),
    Task::waits(ATLAS, "Move the invoice table to the new grid"),
    Task::waits(LEDGER, "Idempotency keys for refunds"),
    Task::waits(PULSE, "Count swims in metres everywhere"),
    Task::waits(TIDE_CLI, "Shell completions for nushell"),
];

const MORNING: [Task; 8] = [
    Task::of(&rested::READY, QueueStep::Done),
    Task::of(&others::RATE_LIMITS, QueueStep::Done),
    Task::of(&others::RINGS, QueueStep::Done),
    Task::of(&rested::RED_AT_THE_END, QueueStep::Failed),
    Task::of(&others::COMPLETIONS, QueueStep::Stopped),
    Task {
        step: QueueStep::Skipped,
        ..Task::waits(TIDE_CLI, "Shell completions for nushell")
    },
    Task::of(&splits::ROLE, QueueStep::Working),
    Task::of(&sign_in::ASKING, QueueStep::Asked),
];

const SCHEDULES: u32 = 740;
struct Often {
    project: usize,
    text: &'static str,
    days: RoutineDays,
    at: (u32, u32),
    is_on: bool,
}

const SCHEDULE: [Often; 3] = [
    Often {
        project: HARBOR,
        text: "Check the dependencies for known holes",
        days: RoutineDays::Weekdays,
        at: (9, 0),
        is_on: true,
    },
    Often {
        project: ATLAS,
        text: "Read the errors of the night and propose fixes",
        days: RoutineDays::Every,
        at: (7, 30),
        is_on: true,
    },
    Often {
        project: LEDGER,
        text: "Compare the licences with the list",
        days: RoutineDays::On(Weekday::Mon),
        at: (18, 0),
        is_on: false,
    },
];

fn schedule(now: DateTime<Utc>) -> impl Iterator<Item = BusEvent> {
    let all = (0u32..).zip(SCHEDULE);
    all.filter_map(move |(at, often)| {
        let project = u32::try_from(often.project).unwrap_or(0);
        let (hour, minute) = often.at;
        let draft = RoutineDraft {
            task: QueueDraft::new(project_id(project), often.text),
            days: often.days,
            clock: NaiveTime::from_hms_opt(hour, minute, 0)?,
        };
        let id = RoutineId::from_u128(u128::from(SCHEDULES + at));
        let routine = Routine::new(id, draft, now + TimeDelta::milliseconds(i64::from(at)));
        let routine = routine.turned(often.is_on, now);
        Some(BusEvent::QueueRoutine(routine.into()))
    })
}

fn id(position: usize) -> QueueTaskId {
    let number = u128::from(TASKS) + position as u128;
    QueueTaskId::from_uuid(Uuid::from_u128(number))
}

pub(super) fn queued(tasks: &[Task], put_at: DateTime<Utc>) -> Vec<QueuedTask> {
    (0u32..)
        .zip(tasks)
        .map(|(position, task)| {
            let project = u32::try_from(task.project).unwrap_or(0);
            let draft = QueueDraft::new(project_id(project), in_the_tongue(task.text));
            let mut queued = QueuedTask::new(draft, position, put_at);
            queued.id = id(position as usize);
            queued.step = task.step;
            queued.session_id = task.session.map(|role| session_id(role.key));
            queued.started_at = queued.session_id.map(|_| put_at);
            queued
        })
        .collect()
}

pub(super) fn told(tasks: Vec<QueuedTask>) -> impl Iterator<Item = BusEvent> {
    let rules = BusEvent::QueueState(QueueRules::default().into());
    let tasks = tasks.into_iter();
    std::iter::once(rules).chain(tasks.map(|task| BusEvent::QueueTask(task.into())))
}

pub(super) fn evening(now: DateTime<Utc>) -> Vec<BusEvent> {
    let mut tasks = queued(&EVENING, now - TimeDelta::minutes(12));
    let hour = now.with_minute(0).and_then(|at| at.with_second(0));
    let later = hour.unwrap_or(now) + TimeDelta::hours(5);
    let after = |place: usize, rule| (TaskAfter::Task(id(place), rule), id(place));
    let (tests, first) = after(0, AfterRule::Good);
    let (completions, before) = after(5, AfterRule::Any);
    for (place, waits, why) in [
        (1, TaskAfter::Now, QueueReason::Places),
        (2, tests, QueueReason::AfterTask(first)),
        (3, TaskAfter::Now, QueueReason::Places),
        (4, TaskAfter::Time(later), QueueReason::AfterTime(later)),
        (5, TaskAfter::Now, QueueReason::Places),
        (6, completions, QueueReason::AfterTask(before)),
    ] {
        (tasks[place].after, tasks[place].reason) = (waits, Some(why));
    }
    told(tasks).chain(schedule(now)).collect()
}

const WORKS_SINCE: u32 = 470;
const ASKED: (u32, u32) = (250, 274);
const SKIPPED: u32 = 249;

pub(super) struct Over {
    pub(super) outcome: Outcome,
    pub(super) reason: Option<QueueReason>,
    pub(super) resets: u32,
    pub(super) notices: &'static [&'static str],
    pub(super) runs: &'static [(u32, u32)],
    pub(super) dollars: f64,
    pub(super) changed: u32,
}

pub(super) const PLAIN: Over = Over {
    outcome: Outcome::NotProven,
    reason: None,
    resets: 0,
    notices: &[],
    runs: &[],
    dollars: 0.,
    changed: 0,
};

impl Over {
    fn stretches(&self, began: DateTime<Utc>) -> Vec<Stretch> {
        let at = |minutes: u32| began + TimeDelta::minutes(i64::from(minutes));
        let runs = self.runs.iter().enumerate();
        let runs = runs.map(|(number, (from, to))| Stretch {
            began_at: at(*from),
            ended_at: at(*to),
            is_after_a_limit: number > 0,
        });
        runs.collect()
    }

    fn minutes(&self) -> u32 {
        self.runs.iter().map(|(from, to)| to - from).sum()
    }
}

fn how_they_ended() -> [Over; 6] {
    [
        Over {
            outcome: Outcome::Proven,
            notices: &[".env"],
            resets: 1,
            runs: &[(118, 130), (180, 222)],
            dollars: 2.8,
            changed: 31,
            ..PLAIN
        },
        Over {
            outcome: Outcome::Proven,
            runs: &[(0, 65)],
            dollars: 3.4,
            changed: 64,
            ..PLAIN
        },
        Over {
            runs: &[(105, 117)],
            dollars: 0.6,
            changed: 6,
            ..PLAIN
        },
        Over {
            outcome: Outcome::Failed,
            reason: Some(QueueReason::Checks("tests".to_owned())),
            runs: &[(66, 104)],
            dollars: 2.1,
            changed: 12,
            ..PLAIN
        },
        Over {
            outcome: Outcome::Stopped,
            reason: Some(QueueReason::Circles("cargo build".to_owned())),
            runs: &[(223, 249)],
            dollars: 1.2,
            changed: 45,
            ..PLAIN
        },
        Over {
            outcome: Outcome::Skipped,
            reason: Some(QueueReason::BeforeNotGood),
            ..PLAIN
        },
    ]
}

fn proof(task: &QueuedTask, over: &Over, ended: DateTime<Utc>) -> Option<Proof> {
    let mut proof = Proof::begins(task.session_id?, &task.text, task.created_at);
    proof.ended_at = ended;
    proof.changes = vec![ProvenChange {
        path: "src/lib.rs".to_owned(),
        added: over.changed * 2,
        removed: over.changed,
    }];
    if over.outcome != Outcome::NotProven {
        proof.checks = vec![ProvenCheck {
            name: "tests".to_owned(),
            command: "make test".to_owned(),
            passed: over.outcome == Outcome::Proven,
            ended: None,
            at: ended,
            started_at: ended - TimeDelta::seconds(20),
            is_outdated: false,
            is_from_earlier: false,
            is_part: false,
            suites: Vec::new(),
        }];
    }
    Some(proof)
}

pub(super) fn ends(task: &mut QueuedTask, over: &Over, began: DateTime<Utc>) -> BusEvent {
    let stretches = over.stretches(began);
    let skipped = began + TimeDelta::minutes(i64::from(SKIPPED));
    let at = stretches.last().map_or(skipped, |run| run.ended_at);
    task.started_at = stretches.first().map(|run| run.began_at);
    task.reason.clone_from(&over.reason);
    task.resets = over.resets;
    (task.ended_at, task.changed_at) = (Some(at), at);
    let private = over.notices.iter().map(|name| (*name).to_owned());
    let private: Vec<String> = private.collect();
    let notices = [Notice::PrivateFiles(private)].into_iter();
    let notices = notices.filter(|_| !over.notices.is_empty());
    let morning = Morning {
        task: task.id,
        outcome: over.outcome,
        reason: over.reason.clone(),
        proof: proof(task, over, at),
        notices: notices.collect(),
        cost: Cost {
            seconds: u64::from(over.minutes() * MINUTE),
            dollars: (over.dollars > 0.).then_some(over.dollars),
            ..Cost::default()
        },
        stretches,
        made_at: at,
    };
    BusEvent::QueueMorning(morning.into())
}

pub(super) fn morning(now: DateTime<Utc>) -> Vec<BusEvent> {
    let began = now - TimeDelta::seconds(i64::from(NIGHT));
    let mut tasks = queued(&MORNING, began + TimeDelta::minutes(2));
    tasks[5].after = TaskAfter::Task(id(4), AfterRule::Good);
    let after = |minutes: u32| began + TimeDelta::minutes(i64::from(minutes));
    tasks[6].started_at = Some(after(WORKS_SINCE));
    (tasks[7].started_at, tasks[7].changed_at) = (Some(after(ASKED.0)), after(ASKED.1));
    let over = tasks.iter_mut().zip(how_they_ended());
    let mornings: Vec<BusEvent> = over.map(|(task, over)| ends(task, &over, began)).collect();
    told(tasks).chain(mornings).collect()
}
