use std::sync::Arc;

use ade_core::{
    AgentStatus, BusEvent, DiffStat, Ended, GateStatus, Proof, ProvenChange, ProvenCheck,
    QueueDraft, QueuedTask, ToolStatus, TraceKind, TracePayload, time,
};
use ade_ui::bar::cell::What;
use ade_ui::ids;
use ade_ui::prefs;
use chrono::TimeDelta;
use gpui_kit::test::TestWindowExt;
use gpui_kit::{TestAppContext, px, size};

use super::{desk, git};
use crate::support::keys::press;
use crate::support::{feed, open_session, project, trace};

#[gpui_kit::test]
fn a_hidden_bar_leaves_the_gear_to_the_projects_and_the_counter_to_the_strip(
    cx: &mut TestAppContext,
) {
    let mut desk = desk(cx);
    assert!(desk.shows(ids::TITLE_WAITING), "the strip counts who waits");
    desk.cx.update(|_, cx| {
        prefs::change(cx, |prefs| prefs.status_bar = false);
    });
    desk.rests();
    assert!(!desk.shows(ids::BAR));
    assert!(
        desk.shows(ids::TITLE_WAITING),
        "with the bar and without it"
    );
    assert!(!desk.shows(ids::SIDEBAR_SETTINGS));
    crate::support::kept::call_the_projects(&desk.shell, desk.cx);
    assert!(
        desk.shows(ids::SIDEBAR_SETTINGS),
        "Settings stand at the foot of the projects"
    );
    crate::support::kept::send_the_projects_away(&desk.shell, desk.cx);
    press(desk.cx, "f6");
    desk.rests();
    assert!(desk.shows(ids::BAR), "its key brings it back");
}

#[gpui_kit::test]
fn every_cell_stays_inside_the_window(cx: &mut TestAppContext) {
    let mut desk = desk(cx);
    for width in [1440., 1184., 1000., 880.] {
        desk.cx.simulate_resize(size(px(width), px(700.)));
        desk.rests();
        let cells = desk.shell.read_with(desk.cx, |shell, cx| {
            let row = shell.bar().read(cx).row().clone();
            row.cells().map(|cell| cell.what).collect::<Vec<What>>()
        });
        let mut before = px(0.);
        for what in cells {
            let Some(cell) = desk
                .cx
                .update(|window, _| window.try_find(what.id()).map(|it| it.bounds()))
            else {
                continue;
            };
            assert!(cell.left() >= before, "{what:?} at {width}");
            before = cell.right();
        }
        assert!(before <= px(width - 12.), "{before} at {width}");
    }
}

#[gpui_kit::test]
fn a_simple_question_does_not_repeat_the_last_pass_in_the_bar(cx: &mut TestAppContext) {
    let mut desk = desk(cx);
    let at = time::now();
    let mut proof = Proof::begins(desk.chat.id, "Uneven splits", at);
    proof.changes.push(ProvenChange {
        path: "src/bill.rs".to_owned(),
        added: 4,
        removed: 1,
    });
    proof.checks.push(ProvenCheck {
        name: "tests".to_owned(),
        command: "flutter test".to_owned(),
        passed: true,
        ended: Some(Ended::Passed),
        at,
        started_at: at,
        is_outdated: false,
        is_from_earlier: false,
        suites: Vec::new(),
        is_part: false,
    });
    desk.turns(|chat| {
        chat.agent_status = AgentStatus::ReadyForReview;
        chat.gate_status = GateStatus::Passed;
        chat.diff = DiffStat {
            added: 61,
            removed: 9,
            files: 1,
        };
    });
    feed(&desk.shell, desk.cx, vec![BusEvent::Proof(Arc::new(proof))]);
    desk.rests();
    assert_eq!(desk.says(ids::BAR_CHECKS), "Tests passed");

    let root = desk.chat.project_root.clone();
    let mut clean = git(&root, 0, 1);
    clean.files.clear();
    desk.cockpit.update(desk.cx, |cockpit, cx| {
        cockpit.show_git(root.clone(), clean, cx);
    });
    time::hold(at + TimeDelta::seconds(2));
    desk.turns(|chat| {
        chat.diff = DiffStat::default();
    });
    let question = trace(&desk.chat, TraceKind::Prompt, "What does this file do?");
    let mut read = trace(&desk.chat, TraceKind::ToolCall, "");
    read.payload = TracePayload::Tool {
        tool: "Read".to_owned(),
        input: serde_json::json!({ "file_path": "src/bill.rs" }),
        output: Some(String::new()),
        status: ToolStatus::Completed,
    };
    feed(
        &desk.shell,
        desk.cx,
        vec![
            BusEvent::Trace(Arc::new(question)),
            BusEvent::Trace(Arc::new(read)),
        ],
    );
    desk.rests();
    assert!(!desk.shows(ids::BAR_CHECKS));
}

#[gpui_kit::test]
fn a_hidden_bar_still_says_how_many_are_in_the_queue(cx: &mut TestAppContext) {
    let mut desk = desk(cx);
    let harbor = project("harbor_app");
    let task = QueuedTask::new(QueueDraft::new(harbor.id, "Receipts"), 0, time::now());
    feed(
        &desk.shell,
        desk.cx,
        vec![
            BusEvent::Project(Arc::new(harbor)),
            BusEvent::QueueTask(Arc::new(task)),
        ],
    );
    open_session(&desk.shell, desk.cx, desk.chat.id);
    desk.cx.update(|_, cx| {
        prefs::change(cx, |prefs| prefs.status_bar = false);
    });
    desk.rests();
    assert!(
        desk.shows(ids::BAR) && desk.shows(ids::BAR_QUEUE),
        "the queue brings the bar back in a session"
    );
    assert!(
        desk.says(ids::BAR_QUEUE).contains("in the queue")
            || desk.says(ids::BAR_QUEUE).contains("в очереди"),
        "{}",
        desk.says(ids::BAR_QUEUE)
    );
    assert!(
        !desk.shows(ids::BAR_BRANCH) && !desk.shows(ids::BAR_VERSION),
        "a forced bar says only what is in the way"
    );
}
