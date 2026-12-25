use ade_core::{
    AgentStatus, Cause, DiffStat, Fact, GateStatus, Limit, Line as Said, SessionTask, TaskSession,
    TaskState, Trouble, wish,
};
use ade_words::Told;
use chrono::{DateTime, TimeDelta, Utc};

use crate::cockpit::Awaited;
use crate::crew::together;
use crate::signal::{Around, Files, Line, Turn, line};

const DONE: usize = 3;
const STEPS: usize = 5;
const UNTIL_RESET: TimeDelta = TimeDelta::minutes(225);

type Make = fn(&mut TaskSession, &mut Around, DateTime<Utc>);

pub(crate) struct Sample {
    title: &'static str,
    make: Make,
}

fn working(title: &str, now: DateTime<Utc>) -> TaskSession {
    let mut session = TaskSession::new(title, "Do it", "/work/harbor_app");
    session.agent_status = AgentStatus::Working;
    session.heard_at = Some(now);
    session.turn_started_at = Some(now);
    session.diff = DiffStat {
        added: 9,
        removed: 1,
        files: 2,
    };
    let steps = (0..STEPS).map(|at| {
        let mut step = SessionTask::new(format!("Step {at}"));
        if at < DONE {
            step.state = TaskState::Done;
        }
        step
    });
    session.tasks = steps.collect();
    session
}

fn asks(session: &mut TaskSession, attention: impl Into<Said>) {
    session.agent_status = AgentStatus::NeedsYou;
    session.asks_for(attention);
}

fn begins(session: &mut TaskSession, told: Told, since: DateTime<Utc>) {
    session.goes_back_to(told, since);
}

fn runs(session: &mut TaskSession, command: &str, since: DateTime<Utc>) {
    session.goes_back_to(Fact::Runs(wish::of(command)), since);
}

fn two() -> Awaited {
    let names = ["Builder 2", "Tester"].map(str::to_owned);
    Awaited::Named {
        names: together(&names, names.len()),
        at_work: names.len(),
    }
}

impl Sample {
    pub(crate) fn told(&self, now: DateTime<Utc>) -> (TaskSession, Line) {
        let mut session = working(self.title, now);
        let mut around = Around {
            is_open: true,
            turn: Turn {
                files: Files::Edited,
                ..Turn::default()
            },
            ..Around::default()
        };
        (self.make)(&mut session, &mut around, now);
        let line = line(&session, &around, now);
        (session, line)
    }
}

pub(crate) const SAMPLES: [Sample; 30] = [
    Sample {
        title: "Uneven splits for shared expenses",
        make: |session, _, now| {
            begins(
                session,
                Told::Reading {
                    file: "split_sheet.dart".to_owned(),
                },
                now,
            )
        },
    },
    Sample {
        title: "Tax rates by country",
        make: |session, _, now| session.goes_back_to(Told::SearchingTheProject, now),
    },
    Sample {
        title: "Empty state for the payments list",
        make: |session, _, now| {
            begins(
                session,
                Told::Editing {
                    file: "PaymentsList.tsx".to_owned(),
                },
                now,
            )
        },
    },
    Sample {
        title: "Offline queue",
        make: |session, _, _| session.does(Told::Thinking),
    },
    Sample {
        title: "Idempotency keys for POST /transfers",
        make: |session, _, now| runs(session, "npm test", now),
    },
    Sample {
        title: "Order history",
        make: |session, around, now| {
            begins(
                session,
                Told::Checking {
                    name: "tests".to_owned(),
                },
                now,
            );
            around.approved = ["tests", "lint", "types"].map(str::to_owned).to_vec();
        },
    },
    Sample {
        title: "Search index",
        make: |session, _, now| runs(session, "npm install left-pad", now),
    },
    Sample {
        title: "Seed data for the demo",
        make: |session, _, now| runs(session, "frobnicate --all && exit 3", now),
    },
    Sample {
        title: "Slow tests",
        make: |session, _, now| {
            session.goes_back_to(
                Fact::Runs(wish::of("npm test")),
                now - TimeDelta::seconds(372),
            );
        },
    },
    Sample {
        title: "Receipts from the camera",
        make: |_, around, _| around.awaited = Some(two()),
    },
    Sample {
        title: "Shared trips",
        make: |_, around, _| around.awaited = Some(Awaited::Many { at_work: 6 }),
    },
    Sample {
        title: "Trip export",
        make: |session, _, now| {
            session.does(Told::Thinking);
            session.heard_at = Some(now - TimeDelta::seconds(380));
        },
    },
    Sample {
        title: "Dark mode",
        make: |session, around, _| {
            session.agent_status = AgentStatus::Idle;
            session.tasks.clear();
            around.starts = true;
        },
    },
    Sample {
        title: "Biometric unlock on the sign-in screen",
        make: |session, _, _| asks(session, "Which port should it take?"),
    },
    Sample {
        title: "Invoice table: sticky header and column resize",
        make: |session, _, _| asks(session, Fact::Wants(wish::of("npm install left-pad"))),
    },
    Sample {
        title: "Drafts offline",
        make: |session, _, _| asks(session, Told::PlanReady),
    },
    Sample {
        title: "Sign-in",
        make: |session, around, _| {
            asks(session, Told::HasAQuestion);
            around.asks_in_the_terminal = true;
        },
    },
    Sample {
        title: "Weekly report",
        make: |session, _, _| {
            session.agent_status = AgentStatus::NeedsYou;
            session.trouble = Some(Trouble::new(Cause::SignedOut));
        },
    },
    Sample {
        title: "Currency picker",
        make: |session, around, _| {
            session.agent_status = AgentStatus::GateFailed;
            session.gate_status = GateStatus::Failed;
            around.turn.failed = vec!["tests".to_owned()];
        },
    },
    Sample {
        title: "Map tiles",
        make: |session, _, _| {
            session.agent_status = AgentStatus::Failed;
            session.trouble = Some(Trouble::new(Cause::Crashed { code: 1 }));
        },
    },
    Sample {
        title: "Image cache",
        make: |session, _, now| {
            session.agent_status = AgentStatus::NeedsYou;
            let limit = Trouble::new(Cause::Limit(Limit::FiveHour));
            session.trouble = Some(limit.resetting(Some(now + UNTIL_RESET)));
        },
    },
    Sample {
        title: "Long import",
        make: |session, _, now| {
            session.agent_status = AgentStatus::NeedsYou;
            let limit = Trouble::new(Cause::Limit(Limit::FiveHour));
            session.trouble = Some(limit.resetting(Some(now - TimeDelta::minutes(1))));
        },
    },
    Sample {
        title: "Push texts",
        make: |session, around, _| {
            session.agent_status = AgentStatus::Idle;
            around.queued = 1;
        },
    },
    Sample {
        title: "Rate limit headers on /accounts",
        make: |session, around, _| {
            session.agent_status = AgentStatus::ReadyForReview;
            session.gate_status = GateStatus::Passed;
            session.tasks.clear();
            around.turn.passed = vec!["tests".to_owned()];
        },
    },
    Sample {
        title: "Widget timeline",
        make: |session, _, _| {
            session.agent_status = AgentStatus::ReadyForReview;
            session.tasks.clear();
        },
    },
    Sample {
        title: "Deep links",
        make: |session, _, _| session.agent_status = AgentStatus::ReadyForReview,
    },
    Sample {
        title: "Release notes",
        make: |session, around, _| {
            session.agent_status = AgentStatus::Idle;
            around.turn.files = Files::Untouched;
            session.tasks.clear();
        },
    },
    Sample {
        title: "New session",
        make: |session, _, _| {
            session.agent_status = AgentStatus::Idle;
            session.prompt.clear();
            session.turn_started_at = None;
        },
    },
    Sample {
        title: "Dark icons",
        make: |session, _, _| {
            session.agent_status = AgentStatus::Idle;
            session.does(Told::Interrupted);
        },
    },
    Sample {
        title: "Old task",
        make: |session, around, _| {
            session.agent_status = AgentStatus::Done;
            around.is_open = false;
        },
    },
];
