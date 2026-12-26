use std::sync::Arc;
use std::time::Duration;

use ade_core::{AgentStatus, BusEvent, SessionId, TaskSession, TraceKind, TracePayload, time};
use ade_project::{CONFIG_FILE, Run};
use ade_ui::{Shell, ids, layout_memory};
use gpui_kit::base::test_support::texts;
use gpui_kit::test::TestWindowExt;
use gpui_kit::{Entity, TestAppContext, VisualTestContext};
use tempfile::TempDir;

use crate::support::forge::a_chat_in;
use crate::support::pointer::bounds;
use crate::support::review::{Desk, FILE, desk};
use crate::support::settings::{click, typed};
use crate::support::wakeups::live_for;
use crate::support::{feed, frame, open, open_session, trace, wait_until, world};

const GONE: Duration = Duration::from_millis(400);

fn is_drawn(cx: &mut VisualTestContext, words: &str) -> bool {
    frame(cx);
    cx.update(|window, _| texts(window).iter().any(|text| text.text() == words))
}

fn begins_a_turn(
    shell: &Entity<Shell>,
    (desk, id): (&Desk, SessionId),
    cx: &mut VisualTestContext,
) {
    let mut session = desk.cockpit.read_with(cx, |cockpit, _| {
        TaskSession::clone(cockpit.state().session(id).unwrap())
    });
    session.agent_status = AgentStatus::Working;
    session.turn_started_at = Some(time::now());
    session.touch();
    session.updated_at += chrono::Duration::milliseconds(5);
    feed(shell, cx, vec![BusEvent::Session(Arc::new(session))]);
}

#[gpui_kit::test]
fn a_new_task_takes_the_panel_back_from_the_last_commit(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let desk = desk(&shell, cx);
    let chat = a_chat_in(&desk, cx);
    desk.edit(cx);
    desk.repo.commit_all("Reword the notes");
    wait_until(cx, "the commit", |cx| is_drawn(cx, "Committed"));

    begins_a_turn(&shell, (&desk, chat), cx);
    assert!(!is_drawn(cx, "Committed"), "that was the task before");
    assert!(bounds(cx, ids::CHANGES_MADE).is_none());
    live_for(GONE, cx);
    assert!(bounds(cx, ids::CHANGES_REVIEW).is_some());

    desk.repo.write(FILE, "one line\n");
    wait_until(cx, "the edit that goes on", |cx| {
        frame(cx);
        bounds(cx, ids::changed_file(FILE)).is_some()
    });
}

#[gpui_kit::test]
fn a_config_that_usta_wrote_is_signed(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let desk = desk(&shell, cx);
    let home = TempDir::new().unwrap();
    desk.cockpit.update(cx, |cockpit, cx| {
        cockpit.use_home(home.path().to_path_buf(), cx);
        let run = Run {
            dev: Some("npm run dev".to_owned()),
            ..Run::default()
        };
        cockpit.save_run(desk.project, run, cx);
    });
    desk.edit(cx);
    let aside = |cx: &mut VisualTestContext| bounds(cx, ids::CHANGES_SET_ASIDE).is_some();
    wait_until(cx, "the config to stand aside", |cx| {
        frame(cx);
        aside(cx)
    });
    assert!(bounds(cx, ids::changed_file(CONFIG_FILE)).is_none());
    click(ids::CHANGES_TAKE_ALONG, cx);
    wait_until(cx, "the signature", |cx| is_drawn(cx, "written by Usta"));
    assert!(!aside(cx), "it goes along now");

    desk.repo
        .write(CONFIG_FILE, "[run]\ndev = \"npm run other\"\n");
    wait_until(cx, "the signature to go", |cx| {
        !is_drawn(cx, "written by Usta")
    });
    assert!(bounds(cx, ids::changed_file(CONFIG_FILE)).is_some());
}

#[gpui_kit::test]
fn the_commit_of_a_task_leaves_the_config_of_usta_where_it_is(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let desk = desk(&shell, cx);
    let home = TempDir::new().unwrap();
    desk.cockpit.update(cx, |cockpit, cx| {
        cockpit.use_home(home.path().to_path_buf(), cx);
        let run = Run {
            dev: Some("npm run dev".to_owned()),
            ..Run::default()
        };
        cockpit.save_run(desk.project, run, cx);
    });
    desk.edit(cx);
    wait_until(cx, "the config to stand aside", |cx| {
        frame(cx);
        bounds(cx, ids::CHANGES_SET_ASIDE).is_some()
    });
    typed(ids::CHANGES_MESSAGE, "Reword the notes", cx);
    click(ids::CHANGES_COMMIT, cx);
    desk.wait_for_git(cx);
    desk.wait_for(cx, "the commit", |view| view.files.is_empty());
    let taken = desk.repo.git(&["show", "--name-only", "--format=", "HEAD"]);
    assert_eq!(taken.trim(), FILE);
    let left = desk.repo.git(&["status", "--porcelain", "-uall"]);
    assert_eq!(left.trim(), format!("?? {CONFIG_FILE}"));
    let note = desk.note(cx).map(|(told, _)| told).unwrap_or_default();
    assert!(!note.contains("config"), "{note}");
}

#[gpui_kit::test]
fn the_word_of_the_button_is_an_event_and_the_same_word_of_a_person_a_message(
    cx: &mut TestAppContext,
) {
    let (shell, cx) = open(cx, None);
    let (_, running, _, events) = world();
    feed(&shell, cx, events);
    open_session(&shell, cx, running.id);
    let says = |text: &str| {
        let payload = TracePayload::Text {
            text: text.to_owned(),
        };
        let said = trace(&running, TraceKind::Prompt, text).with_payload(payload);
        said.finished()
    };
    let (by_hand, by_a_press) = (says("continue"), says("continue"));
    let (asked_id, id) = (by_hand.id, by_a_press.id);
    cx.update(|_, cx| layout_memory::change(cx, |kept| kept.went_on.push(id)));
    let events = [by_hand, by_a_press].map(|event| BusEvent::Trace(Arc::new(event)));
    feed(&shell, cx, events.into());
    live_for(GONE * 2, cx);
    frame(cx);
    cx.update(|window, _| {
        assert!(window.try_find(ids::prompt(asked_id)).is_some());
        assert!(window.try_find(ids::prompt(id)).is_none());
        assert!(window.find(ids::timeline_row(id)).visible());
    });
}
