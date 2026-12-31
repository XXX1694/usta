use chrono::{DateTime, Local, TimeDelta, TimeZone, Utc};

use super::beat::{Beat, Role};
use super::cast::{ATLAS, LEDGER, PULSE};
use super::queue::{Over, PLAIN, Task, ends, queued, told};
use super::teller::Teller;
use crate::bus::BusEvent;
use crate::queue::{AfterRule, Outcome, QueueReason, QueueStep, TaskAfter};
use crate::session::{AgentStatus, DiffStat, GateStatus};

const BEDTIME: u32 = 23;
const LEAST: TimeDelta = TimeDelta::hours(8);

const fn done(key: u32, project: usize, title: &'static str, diff: (u32, u32, u32)) -> Role {
    let (added, removed, files) = diff;
    Role {
        key,
        project,
        title,
        prompt: title,
        slot: Some(2),
        status: AgentStatus::ReadyForReview,
        gate: GateStatus::Passed,
        diff: DiffStat {
            added,
            removed,
            files,
        },
        activity: Some("Ready for review"),
        ..Role::CLAUDE
    }
}

const REFUNDS: Role = Role {
    branch: "feature/refund-keys",
    beats: &[Beat::Prompt("Keys for refunds, so none is paid twice")],
    ..done(
        62,
        LEDGER,
        "Keys for refunds, so none is paid twice",
        (128, 14, 5),
    )
};
const INVOICES: Role = Role {
    branch: "feature/invoice-grid",
    beats: &[Beat::Prompt("Move the invoices to the new table")],
    ..done(63, ATLAS, "Move the invoices to the new table", (94, 61, 7))
};
const SWIMS: Role = Role {
    branch: "fix/swims-in-metres",
    beats: &[Beat::Prompt("Count swims in metres everywhere")],
    ..done(64, PULSE, "Count swims in metres everywhere", (37, 12, 3))
};

const DONE: [&Role; 3] = [&REFUNDS, &INVOICES, &SWIMS];

const ENDED: [Over; 3] = [
    Over {
        outcome: Outcome::Proven,
        runs: &[(4, 96)],
        dollars: 3.1,
        changed: 57,
        ..PLAIN
    },
    Over {
        outcome: Outcome::Proven,
        runs: &[(97, 160), (240, 318)],
        resets: 1,
        dollars: 4.2,
        changed: 61,
        ..PLAIN
    },
    Over {
        outcome: Outcome::Proven,
        runs: &[(319, 371)],
        dollars: 1.4,
        changed: 12,
        ..PLAIN
    },
];

fn bedtime(now: DateTime<Utc>) -> DateTime<Utc> {
    let latest = (now - LEAST).with_timezone(&Local);
    let days = [0, 1].map(|days| latest.date_naive() - TimeDelta::days(days));
    let evenings = days.into_iter().filter_map(|day| {
        let at = day.and_hms_opt(BEDTIME, 0, 0)?;
        Local.from_local_datetime(&at).earliest()
    });
    let mut gone = evenings.filter(|at| *at <= latest);
    gone.next().map_or(now - LEAST, |at| at.with_timezone(&Utc))
}

pub(super) fn falls(now: DateTime<Utc>) -> Vec<BusEvent> {
    let tasks = DONE.map(|role| Task::waits(role.project, role.title));
    let mut tasks = queued(&tasks, now);
    let first = tasks[0].id;
    for task in &mut tasks {
        task.reason = Some(QueueReason::Places);
    }
    tasks[1].after = TaskAfter::Task(first, AfterRule::Any);
    tasks[1].reason = Some(QueueReason::AfterTask(first));
    told(tasks).collect()
}

pub(super) fn is_over(now: DateTime<Utc>) -> (DateTime<Utc>, Vec<BusEvent>) {
    let left = bedtime(now);
    let mut events = Vec::new();
    for role in DONE {
        events.extend(Teller::telling(role, now).take_events());
    }
    let mut tasks = queued(&DONE.map(|role| Task::of(role, QueueStep::Done)), left);
    let over = tasks.iter_mut().zip(&ENDED);
    let mornings: Vec<BusEvent> = over.map(|(task, over)| ends(task, over, left)).collect();
    events.extend(told(tasks));
    events.extend(mornings);
    (left, events)
}
