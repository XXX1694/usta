use std::path::PathBuf;
use std::sync::Arc;

use ade_core::{
    BusEvent, BusRecv, Cause, PlanUsage, Proof, ProvenChange, ProvenCheck, QueueDraft, QueueReason,
    QueueRules, QueueStep, QueuedTask, TaskSession, Trouble, time,
};
use chrono::TimeDelta;
use gpui_kit::{App, Entity};
use serde_json::json;

use super::phones::named_in;
use crate::bar::facts::{Reading, Spot};
use crate::cockpit::Cockpit;
use crate::release::{self, Brought, Hands, Heard, Way};
use crate::shell::Shell;
use crate::tokens::motion;

const WHICH: &str = "USTA_STAGE_BAR";
const THEN: char = '/';
const NEWER: &str = "v0.7.1-beta.99";
const SERVER: &str = "dart";
const TASKS: [&str; 5] = [
    "Receipts for expenses",
    "Cover the split sheet with tests",
    "Move the invoice table to the new grid",
    "Idempotency keys for refunds",
    "Count swims in metres everywhere",
];

fn proof(of: &TaskSession, has_passed: bool) -> Proof {
    let now = time::now();
    let check = |name: &str, command: &str| ProvenCheck {
        name: name.to_owned(),
        command: command.to_owned(),
        passed: has_passed,
        ended: None,
        at: now,
        started_at: now - TimeDelta::seconds(20),
        is_outdated: false,
        is_from_earlier: false,
        is_part: false,
        suites: Vec::new(),
    };
    let mut proof = Proof::begins(of.id, "Uneven splits", now);
    proof.changes = vec![ProvenChange {
        path: "lib/splits/split_sheet.dart".to_owned(),
        added: 61,
        removed: 9,
    }];
    proof.checks = match has_passed {
        true => vec![check("tests", "flutter test")],
        false => vec![
            check("tests", "flutter test"),
            check("lint", "dart analyze"),
        ],
    };
    proof
}

fn queue(is_out_of_limit: bool) -> Vec<BusEvent> {
    let now = time::now();
    let resets = now + TimeDelta::minutes(95);
    let project = ade_core::ProjectId::new();
    let tasks = (0..).zip(TASKS).map(|(position, text)| {
        let mut task = QueuedTask::new(QueueDraft::new(project, text), position, now);
        if is_out_of_limit && position == 0 {
            task.step = QueueStep::Limited;
            task.reason = Some(QueueReason::FiveHour);
            task.continue_at = Some(resets);
        }
        BusEvent::QueueTask(Arc::new(task))
    });
    let rules = BusEvent::QueueState(Arc::new(QueueRules::default()));
    [rules].into_iter().chain(tasks).collect()
}

fn turned(of: &TaskSession, turn: impl FnOnce(&mut TaskSession)) -> Vec<BusEvent> {
    let mut session = of.clone();
    turn(&mut session);
    session.touch();
    vec![BusEvent::Session(Arc::new(session))]
}

fn plan(five_hour: u8) -> PlanUsage {
    PlanUsage {
        five_hour_percent: Some(five_hour),
        weekly_percent: Some(12),
        five_hour_resets_at: Some(time::now() + TimeDelta::minutes(95)),
        weekly_resets_at: None,
    }
}

fn is_ahead(session: &TaskSession, cockpit: &Entity<Cockpit>, cx: &mut App) {
    cockpit.update(cx, |cockpit, cx| {
        let Some(mut git) = cockpit.git_of(session).map(|git| (**git).clone()) else {
            return;
        };
        git.snapshot.upstream = Some(format!("origin/{}", git.branch_label()));
        (git.snapshot.ahead, git.snapshot.behind) = (1, 2);
        cockpit.show_git(session.project_root.clone(), git, cx);
    });
}

fn is_offered(cx: &mut App) {
    let answer = Heard::Answer(json!({ "tag_name": NEWER }).to_string());
    let hands = Hands {
        finds: Arc::new(|| Way::Itself),
        brings: Arc::new(|_, _, _| Ok(Brought::Image(PathBuf::new()))),
        begins: Arc::new(|_| Ok(())),
    };
    let door: release::Door = Arc::new(move || answer.clone());
    release::watch(env!("CARGO_PKG_VERSION"), Some("41"), door, hands, cx);
}

fn plays(part: &str, chat: &TaskSession, shell: &Entity<Shell>, cx: &mut App) {
    let cockpit = shell.read(cx).cockpit().clone();
    let events = match part {
        "queue" => queue(false),
        "limit" => {
            let spent = turned(chat, |session| session.plan = Some(plan(100)));
            queue(true).into_iter().chain(spent).collect()
        }
        "near" => turned(chat, |session| session.plan = Some(plan(93))),
        "offline" => turned(chat, |session| {
            session.trouble = Some(Trouble::new(Cause::Offline));
        }),
        "passed" => vec![BusEvent::Proof(Arc::new(proof(chat, true)))],
        "failed" => vec![BusEvent::Proof(Arc::new(proof(chat, false)))],
        "ahead" => {
            is_ahead(chat, &cockpit, cx);
            Vec::new()
        }
        "newer" => {
            is_offered(cx);
            Vec::new()
        }
        "code" => {
            let reading = Reading {
                server: Some(SERVER.to_owned()),
                errors: 2,
                first_error: Some("expected `;`".to_owned()),
                place: Some(Spot {
                    line: 42,
                    column: 7,
                }),
                mode: None,
            };
            let bar = shell.read(cx).bar().clone();
            bar.update(cx, |bar, cx| bar.reads(Some(reading), cx));
            Vec::new()
        }
        _ => Vec::new(),
    };
    cockpit.update(cx, |cockpit, cx| {
        cockpit.receive(events.into_iter().map(BusRecv::Event).collect(), cx);
    });
}

fn chat_of(shell: &Entity<Shell>, cx: &App) -> Option<TaskSession> {
    let view = shell.read(cx).cockpit().read(cx);
    let any = || view.state().active_sessions().next().map(|it| it.id);
    let shown = view.shown_session().or_else(any)?;
    view.state().session(shown).map(|it| TaskSession::clone(it))
}

pub(super) fn set(shell: &Entity<Shell>, cx: &mut App) {
    let Some(which) = named_in(WHICH) else {
        return;
    };
    let shell = shell.clone();
    cx.spawn(async move |cx| {
        for (at, parts) in which.split(THEN).enumerate() {
            if at > 0 {
                cx.background_executor().timer(motion::LONG_LOOK).await;
            }
            cx.update(|cx| {
                for part in parts.split(',') {
                    if let Some(chat) = chat_of(&shell, cx) {
                        plays(part, &chat, &shell, cx);
                    }
                }
            });
        }
    })
    .detach();
}
