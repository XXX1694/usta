use std::sync::Arc;
use std::time::Duration;

use ade_core::{AgentStatus, BusEvent, TaskSession, TraceKind, TracePayload};
use ade_ui::Shell;
use ade_ui::ids;
use chrono::TimeDelta;
use gpui_kit::test::TestWindowExt;
use gpui_kit::{Entity, TestAppContext, VisualTestContext};

use crate::support::keys::{bind, press};
use crate::support::pointer::bounds;
use crate::support::review::{Desk, FILE, desk};
use crate::support::settings::{click, typed};
use crate::support::{feed, frame, open, trace};

const TASK: &str = "Reword the notes of the harbor.";
const THE_ANSWER_HAS_PASSED: Duration = Duration::from_secs(11);

fn asked(shell: &Entity<Shell>, desk: &Desk, cx: &mut VisualTestContext) {
    asked_for(shell, desk, TASK, cx);
}

fn asked_for(shell: &Entity<Shell>, desk: &Desk, task: &str, cx: &mut VisualTestContext) {
    let mut session = desk.cockpit.read_with(cx, |cockpit, _| {
        TaskSession::clone(cockpit.state().session(desk.session).unwrap())
    });
    session.title = "Reword the notes…".to_owned();
    session.prompt = task.to_owned();
    session.touch();
    let mut prompt = trace(&session, TraceKind::Prompt, task).with_payload(TracePayload::Text {
        text: task.to_owned(),
    });
    prompt.started_at += TimeDelta::seconds(5);
    feed(
        shell,
        cx,
        vec![
            BusEvent::Session(Arc::new(session)),
            BusEvent::Trace(Arc::new(prompt)),
        ],
    );
}

fn has_edited(shell: &Entity<Shell>, desk: &Desk, cx: &mut VisualTestContext) {
    let session = desk.cockpit.read_with(cx, |cockpit, _| {
        TaskSession::clone(cockpit.state().session(desk.session).unwrap())
    });
    let edit = TracePayload::FileEdit {
        path: FILE.to_owned(),
        added: 1,
        removed: 1,
        diff: String::new(),
    };
    let mut edit = trace(&session, TraceKind::FileEdit, FILE).with_payload(edit);
    edit.started_at += TimeDelta::seconds(6);
    feed(shell, cx, vec![BusEvent::Trace(Arc::new(edit))]);
}

fn stands(shell: &Entity<Shell>, desk: &Desk, status: AgentStatus, cx: &mut VisualTestContext) {
    let mut session = desk.cockpit.read_with(cx, |cockpit, _| {
        TaskSession::clone(cockpit.state().session(desk.session).unwrap())
    });
    session.agent_status = status;
    session.touch();
    feed(shell, cx, vec![BusEvent::Session(Arc::new(session))]);
}

fn waits_for_a_message(cx: &mut VisualTestContext) -> bool {
    frame(cx);
    cx.update(|window, _| {
        let commit = window.try_find(ids::CHANGES_COMMIT);
        commit.is_none_or(|commit| commit.disabled() == Some(true))
    })
}

fn whole(desk: &Desk) -> String {
    let message = desk.repo.git(&["log", "-1", "--format=%B"]);
    message.trim().to_owned()
}

fn offers_the_request(cx: &mut VisualTestContext) -> bool {
    frame(cx);
    bounds(cx, ids::CHANGES_ADD_THE_REQUEST).is_some()
}

fn height_of_an_empty_field(desk: &Desk, cx: &mut VisualTestContext) -> f32 {
    cx.executor().advance_clock(THE_ANSWER_HAS_PASSED);
    let longer = format!("{}one more\n", desk.repo.read(FILE));
    desk.write(cx, FILE, &longer, 1);
    frame(cx);
    let field = bounds(cx, ids::CHANGES_MESSAGE).unwrap();
    f32::from(field.size.height)
}

fn subject(desk: &Desk) -> String {
    desk.repo.git(&["log", "-1", "--format=%s"])
}

#[gpui_kit::test]
fn a_commit_nobody_named_is_named_after_the_task(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let desk = desk(&shell, cx);
    asked(&shell, &desk, cx);
    desk.edit(cx);
    click(ids::CHANGES_COMMIT, cx);
    desk.wait_for(cx, "the commit to be made", |view| view.files.is_empty());
    assert_eq!(subject(&desk), "Reword the notes of the harbor");
}

#[gpui_kit::test]
fn a_long_request_stays_out_of_the_commit(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let desk = desk(&shell, cx);
    let task = "Reword the notes of the harbor\ncome in as admin, qwe12345, and look";
    asked_for(&shell, &desk, task, cx);
    desk.edit(cx);
    assert!(offers_the_request(cx));
    click(ids::CHANGES_COMMIT, cx);
    desk.wait_for(cx, "the commit to be made", |view| view.files.is_empty());
    assert_eq!(whole(&desk), "Reword the notes of the harbor");
}

#[gpui_kit::test]
fn a_request_is_added_by_a_press_and_goes_as_it_stands_in_the_field(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let desk = desk(&shell, cx);
    let line = "Reword the notes of the harbor so that a guest who comes at night finds";
    let task = format!("{line} the open door\nand the light beside it\nand the bell");
    asked_for(&shell, &desk, &task, cx);
    desk.edit(cx);
    let height = |cx: &mut VisualTestContext| {
        let field = bounds(cx, ids::CHANGES_MESSAGE).unwrap();
        f32::from(field.size.height)
    };
    let one_line = height(cx);
    click(ids::CHANGES_ADD_THE_REQUEST, cx);
    frame(cx);
    assert!(!offers_the_request(cx), "it is in the field");
    assert!(height(cx) > one_line * 2., "every line of it is seen");
    cx.update(|window, cx| window.input("Quietly: ", cx));
    frame(cx);
    click(ids::CHANGES_COMMIT, cx);
    desk.wait_for(cx, "the commit to be made", |view| view.files.is_empty());
    assert_eq!(whole(&desk), format!("Quietly: {line}\n\n{task}"));
    assert_eq!(height_of_an_empty_field(&desk, cx), one_line);
}

#[gpui_kit::test]
fn a_request_goes_under_the_line_a_person_wrote(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let desk = desk(&shell, cx);
    let task = "Reword the notes of the harbor\nand the bell";
    asked_for(&shell, &desk, task, cx);
    desk.edit(cx);
    typed(ids::CHANGES_MESSAGE, "Mine", cx);
    click(ids::CHANGES_ADD_THE_REQUEST, cx);
    press(cx, "enter");
    desk.wait_for(cx, "the commit to be made", |view| view.files.is_empty());
    assert_eq!(whole(&desk), format!("Mine\n\n{task}"));
}

#[gpui_kit::test]
fn a_request_of_one_line_or_with_a_secret_is_not_offered(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let desk = desk(&shell, cx);
    asked(&shell, &desk, cx);
    desk.edit(cx);
    assert!(!offers_the_request(cx), "the line says it all");
    let secret = "Reword the notes of the harbor\nthe password is hunter2";
    asked_for(&shell, &desk, secret, cx);
    assert!(!waits_for_a_message(cx));
    assert!(!offers_the_request(cx));
}

#[gpui_kit::test]
fn a_key_in_the_task_never_names_a_commit(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let desk = desk(&shell, cx);
    let task = "Use sk-ant-api03-AbCdEf1234567890 as the key of the shop";
    asked_for(&shell, &desk, task, cx);
    desk.edit(cx);
    cx.update(|window, _| {
        assert_eq!(window.find(ids::CHANGES_COMMIT).disabled(), Some(true));
    });
}

#[gpui_kit::test]
fn a_name_the_person_gave_a_session_is_not_for_everybody(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let desk = desk(&shell, cx);
    asked(&shell, &desk, cx);
    desk.cockpit.update(cx, |cockpit, cx| {
        assert!(cockpit.rename_session(desk.session, "Do NOT show Peter", cx));
    });
    desk.edit(cx);
    click(ids::CHANGES_COMMIT, cx);
    desk.wait_for(cx, "the commit to be made", |view| view.files.is_empty());
    assert_eq!(subject(&desk), "Reword the notes of the harbor");
}

#[gpui_kit::test]
fn a_file_that_came_after_the_look_stays_out(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let desk = desk(&shell, cx);
    asked(&shell, &desk, cx);
    desk.edit(cx);
    desk.repo.write(".env", "KEY=mine\n");
    click(ids::CHANGES_COMMIT, cx);
    desk.wait_for(cx, "the commit to be made", |view| {
        view.files.iter().all(|file| file.path != FILE)
    });
    let made = desk.repo.git(&["show", "--format=", "--name-only", "HEAD"]);
    assert_eq!(made, FILE);
    let said = desk.said(cx);
    assert!(said.starts_with("Committed as"), "{said}");
    assert!(
        said.ends_with(" without .env, it changed since you looked"),
        "{said}"
    );
}

#[gpui_kit::test]
fn a_file_that_changed_after_the_look_is_shown_again_first(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let desk = desk(&shell, cx);
    asked(&shell, &desk, cx);
    desk.edit(cx);
    let before = desk.repo.git(&["rev-parse", "HEAD"]);
    desk.repo.write(FILE, "half of the next line");
    click(ids::CHANGES_COMMIT, cx);
    desk.wait_for_git(cx);
    assert_eq!(desk.repo.git(&["rev-parse", "HEAD"]), before);
    assert_eq!(desk.said(cx), "The file changed in the meantime");
    desk.wait_for(cx, "the list to be fresh", |view| {
        view.files[0].hunks.len() == 1
    });
    click(ids::CHANGES_COMMIT, cx);
    desk.wait_for(cx, "the commit to be made", |view| view.files.is_empty());
    assert_eq!(subject(&desk), "Reword the notes of the harbor");
}

#[gpui_kit::test]
fn two_sessions_in_one_folder_name_no_commit(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let desk = desk(&shell, cx);
    asked(&shell, &desk, cx);
    has_edited(&shell, &desk, cx);
    desk.edit(cx);
    assert!(!waits_for_a_message(cx));
    desk.start_another(cx);
    desk.open(desk.session, cx);
    assert!(waits_for_a_message(cx), "half of it is of the other one");
}

#[gpui_kit::test]
fn a_session_that_ended_counts_only_while_its_work_is_not_committed(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let desk = desk(&shell, cx);
    asked(&shell, &desk, cx);
    desk.edit(cx);
    for (files, waits) in [(0, false), (2, true)] {
        let mut ended = TaskSession::new("Yesterday", "Yesterday", &desk.repo.root);
        ended.project_id = Some(desk.project);
        ended.agent_status = AgentStatus::Done;
        ended.diff.files = files;
        ended.updated_at += TimeDelta::seconds(5);
        feed(&shell, cx, vec![BusEvent::Session(Arc::new(ended))]);
        assert_eq!(waits_for_a_message(cx), waits, "{files} files of it");
    }
}

#[gpui_kit::test]
fn an_agent_in_the_middle_of_its_work_names_no_commit(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let desk = desk(&shell, cx);
    asked(&shell, &desk, cx);
    has_edited(&shell, &desk, cx);
    desk.edit(cx);
    for (status, waits) in [
        (AgentStatus::Working, true),
        (AgentStatus::ReadyForReview, false),
        (AgentStatus::NeedsYou, true),
    ] {
        stands(&shell, &desk, status, cx);
        assert_eq!(waits_for_a_message(cx), waits, "{status:?}");
    }
}

#[gpui_kit::test]
fn a_secret_file_never_goes_in_without_a_message(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let desk = desk(&shell, cx);
    asked(&shell, &desk, cx);
    desk.edit(cx);
    assert!(!waits_for_a_message(cx));
    desk.write(cx, "config/.env.local", "KEY=mine\n", 1);
    assert!(waits_for_a_message(cx));
}

#[gpui_kit::test]
fn a_commit_takes_two_keys(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let desk = desk(&shell, cx);
    bind(&shell, cx);
    asked(&shell, &desk, cx);
    desk.edit(cx);
    press(cx, "cmd-shift-g");
    press(cx, "enter");
    desk.wait_for(cx, "the commit to be made", |view| view.files.is_empty());
    assert_eq!(subject(&desk), "Reword the notes of the harbor");
}

#[gpui_kit::test]
fn what_the_person_wrote_goes_with_enter(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let desk = desk(&shell, cx);
    asked(&shell, &desk, cx);
    desk.edit(cx);
    typed(ids::CHANGES_MESSAGE, "Say it better", cx);
    press(cx, "enter");
    desk.wait_for(cx, "the commit to be made", |view| view.files.is_empty());
    assert_eq!(subject(&desk), "Say it better");
}

#[gpui_kit::test]
fn without_a_task_since_the_last_commit_a_name_is_still_asked_for(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let desk = desk(&shell, cx);
    desk.edit(cx);
    cx.update(|window, _| {
        assert_eq!(window.find(ids::CHANGES_COMMIT).disabled(), Some(true));
    });
}

#[gpui_kit::test]
fn what_git_says_goes_by_itself_but_never_with_an_undo(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let desk = desk(&shell, cx);
    let passes = |cx: &mut VisualTestContext| {
        cx.executor().advance_clock(Duration::from_secs(11));
        frame(cx);
    };
    desk.edit(cx);
    typed(ids::CHANGES_MESSAGE, "Say it better", cx);
    press(cx, "enter");
    desk.wait_for(cx, "the commit to be made", |view| view.files.is_empty());
    assert!(
        desk.said(cx).starts_with("Committed as"),
        "{}",
        desk.said(cx)
    );
    passes(cx);
    assert_eq!(desk.said(cx), "");

    let longer = format!("{}one more\n", desk.repo.read(FILE));
    let view = desk.write(cx, FILE, &longer, 1);
    click(ids::hunk_revert(FILE, view.files[0].hunks[0].old_start), cx);
    desk.wait_for(cx, "the hunk to be taken back", |view| {
        view.files.is_empty()
    });
    assert_eq!(desk.said(cx), "Change discarded");
    passes(cx);
    assert_eq!(
        desk.said(cx),
        "Change discarded",
        "its Undo is still wanted"
    );
}
