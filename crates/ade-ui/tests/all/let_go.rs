use std::sync::Arc;

use ade_core::{AgentStatus, BusEvent, SessionChange, TaskSession, time};
use ade_ui::ids;
use ade_words::Told;
use chrono::TimeDelta;
use gpui_kit::test::TestWindowExt;
use gpui_kit::{TestAppContext, VisualTestContext};

use crate::support::failing::{CONVERSATION, Stage, shows};
use crate::support::kept::{kept, open};
use crate::support::mac::until;
use crate::support::review::desk;
use crate::support::wakeups::pass;
use crate::support::{self, cockpit, feed, frame, open_session, session};

const UNTIL_ITS_ROOM_CLOSES: usize = 40;
const TALKS: &str = "start; while :; do hear; prompt; answer \"Done.\"; done\n";

fn listed(cx: &mut VisualTestContext, id: ade_core::SessionId) -> bool {
    cx.update(|window, _| window.try_find(ids::pill(id)).is_some())
}

fn said_of(session: &TaskSession, cx: &mut VisualTestContext) -> String {
    let row = ids::pill(session.id);
    cx.update(|window, _| {
        let label = window.find(row).label().map(str::to_owned);
        label.unwrap_or_default()
    })
}

#[gpui_kit::test]
fn a_session_whose_agent_usta_let_go_stands_as_it_did(cx: &mut TestAppContext) {
    let kept = kept(0);
    let ready = |title: &str| {
        let mut ready = session(&kept.project, title, AgentStatus::ReadyForReview);
        ready.agent_session = Some(CONVERSATION.to_owned());
        ready.does("The total is right now");
        ready
    };
    let evening = ready("Fix the total");
    let mut long_ago = SessionChange::LetGo.on(&ready("Old idea")).unwrap();
    long_ago.updated_at = time::now() - TimeDelta::days(4);
    let mut over = ready("Tax");
    (over.agent_status, over.activity) = (AgentStatus::Done, None);
    over.does(Told::EndedInUsta);
    let (shell, cx) = open(cx, &kept, &[&evening, &long_ago, &over]);
    let before = said_of(&evening, cx);
    assert!(!listed(cx, long_ago.id) && !listed(cx, over.id));

    let morning = SessionChange::LetGo.on(&evening).unwrap();
    feed(&shell, cx, vec![BusEvent::Session(Arc::new(morning))]);
    frame(cx);
    assert!(listed(cx, evening.id), "it does not leave the strip");
    assert_eq!(said_of(&evening, cx), before, "it is as ready as before");
    let view = cockpit(&shell, cx);
    view.read_with(cx, |view, _| assert_eq!(view.state().needs_you_count(), 0));
    open_session(&shell, cx, evening.id);
    for id in [ids::SESSION_NOTICE, ids::SESSION_ENDED, ids::SESSION_RESUME] {
        assert!(!shows(id, cx), "{id}: there is nothing to do about it");
    }

    view.update(cx, |view, cx| view.archive_session(evening.id, true, cx));
    pass(UNTIL_ITS_ROOM_CLOSES, cx);
    assert!(!listed(cx, evening.id), "the person puts it away");
}

#[gpui_kit::test]
fn a_commit_is_seen_by_a_session_whose_agent_was_let_go(cx: &mut TestAppContext) {
    let (shell, cx) = support::open(cx, None);
    let desk = desk(&shell, cx);
    let mut ready = TaskSession::new("Fix the total", "Fix the total", &desk.repo.root)
        .with_project(desk.project)
        .with_agent_status(AgentStatus::ReadyForReview);
    ready.does("The total is right now");
    let gone = SessionChange::LetGo.on(&ready).unwrap();
    feed(&shell, cx, vec![BusEvent::Session(Arc::new(gone))]);
    desk.open(ready.id, cx);
    let changed = |cx: &mut VisualTestContext| {
        desk.cockpit.read_with(cx, |cockpit, _| {
            let known = cockpit.state().session(ready.id).unwrap();
            assert!(known.was_let_go(), "git brings no agent back");
            known.diff.files
        })
    };
    desk.edit(cx);
    until(cx, "the change to be told", |cx| changed(cx) == 1);
    desk.repo.commit_all("the total");
    until(cx, "the commit to be told", |cx| changed(cx) == 0);
}

#[gpui_kit::test]
fn a_message_brings_back_an_agent_that_was_let_go(cx: &mut TestAppContext) {
    let stage = Stage::new(TALKS);
    let (desk, cx) = stage.opens(cx);
    let id = desk.begins(stage.folder.path(), cx);
    desk.is_ready(id, cx);
    desk.says("fix the total", cx);
    until(cx, "the first answer", |cx| {
        !desk.session(id, cx).prompt.is_empty()
            && desk.session(id, cx).agent_status != AgentStatus::Working
    });
    let gone = SessionChange::LetGo.on(&desk.session(id, cx)).unwrap();
    stage.bus.publish(BusEvent::Session(Arc::new(gone)));
    until(cx, "the agent to be let go", |cx| {
        desk.session(id, cx).was_let_go()
    });
    frame(cx);
    assert!(listed(cx, id) && !shows(ids::SESSION_ENDED, cx));

    desk.says("now the tax", cx);
    until(cx, "the message to arrive", |_| {
        let typed = stage.typed();
        typed.iter().any(|line| line.contains("now the tax"))
    });
    let runs = stage.runs();
    assert_eq!(runs.len(), 2, "{runs:?}");
    assert!(runs[1].contains("--resume"), "{runs:?}");
    until(cx, "the queue to be empty", |cx| !shows(ids::QUEUE, cx));
}
