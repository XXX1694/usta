#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use ade_core::{AgentStatus, BusEvent, DiffStat, TaskSession};
use ade_ui::ids;
use gpui_kit::test::TestWindowExt;
use gpui_kit::{TestAppContext, VisualTestContext};

use support::repo::lines;
use support::review::{Desk, FILE, desk};
use support::settings::{click, typed};
use support::{feed, frame, open};

fn can_commit(cx: &mut VisualTestContext) -> bool {
    cx.update(|window, _| window.find(ids::CHANGES_COMMIT).disabled() != Some(true))
}

#[gpui_kit::test]
fn a_commit_that_a_hook_refuses_keeps_its_message(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let desk = desk(&shell, cx);
    desk.write(cx, FILE, &lines(31), 1);
    desk.hook("pre-commit", "echo 'lint: 3 problems' >&2\nexit 1");
    typed(ids::CHANGES_MESSAGE, "Reword the notes", cx);

    click(ids::CHANGES_COMMIT, cx);
    desk.wait_for_git(cx);

    let (said, failed) = desk.note(cx).unwrap();
    assert!(failed);
    assert_eq!(said, "A check of this project stopped the commit");
    let details = desk.details(cx);
    assert!(details.contains("lint: 3 problems"), "{details}");
    assert!(!details.contains("Reword the notes"), "{details}");
    assert!(can_commit(cx), "the message is still in the box");

    desk.hook("pre-commit", "exit 0");
    click(ids::CHANGES_COMMIT, cx);
    desk.wait_for_git(cx);
    assert_eq!(
        desk.repo.git(&["log", "-1", "--format=%s"]),
        "Reword the notes"
    );
    desk.write(cx, FILE, &lines(32), 1);
    assert!(!can_commit(cx), "the committed message left the box");
}

#[gpui_kit::test]
fn words_written_while_the_commit_runs_stay_in_the_box(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let desk = desk(&shell, cx);
    desk.write(cx, FILE, &lines(31), 1);
    typed(ids::CHANGES_MESSAGE, "Reword the notes", cx);
    cx.update(|window, cx| {
        window.click(ids::CHANGES_COMMIT, cx);
        window.click(ids::CHANGES_MESSAGE, cx);
        window.input(" and more", cx);
    });
    assert!(desk.busy(cx), "the commit has not finished yet");
    desk.wait_for_git(cx);

    assert_eq!(
        desk.repo.git(&["log", "-1", "--format=%s"]),
        "Reword the notes"
    );
    desk.write(cx, FILE, &lines(32), 1);
    assert!(can_commit(cx));
}

#[gpui_kit::test]
fn a_commit_that_ends_behind_another_session_settles_its_own_message(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let desk = desk(&shell, cx);
    let other = desk.start_another(cx);
    desk.open(desk.session, cx);
    desk.write(cx, FILE, &lines(31), 1);
    let commit_and_leave = |cx: &mut VisualTestContext| {
        cx.update(|window, cx| {
            window.click(ids::CHANGES_COMMIT, cx);
            desk.cockpit
                .update(cx, |cockpit, cx| cockpit.open_session(other, cx));
        });
        assert!(desk.busy(cx), "the commit has not finished yet");
        desk.wait_for_git(cx);
    };
    desk.hook("pre-commit", "exit 1");
    typed(ids::CHANGES_MESSAGE, "Reword the notes", cx);

    commit_and_leave(cx);
    assert!(!can_commit(cx), "the other session has no message");
    desk.open(desk.session, cx);
    assert!(can_commit(cx), "the refused message came back");

    desk.hook("pre-commit", "exit 0");
    commit_and_leave(cx);
    assert_eq!(
        desk.repo.git(&["log", "-1", "--format=%s"]),
        "Reword the notes"
    );
    desk.open(desk.session, cx);
    desk.write(cx, FILE, &lines(32), 1);
    assert!(!can_commit(cx), "the committed message does not come back");
}

fn two_places(desk: &Desk, cx: &mut VisualTestContext) -> [(gpui_kit::ElementId, u32); 2] {
    let edited = lines(30)
        .replace("line 2\n", "line two\n")
        .replace("line 27\n", "line twenty-seven\n");
    let view = desk.write(cx, FILE, &edited, 2);
    [("line two", 0), ("line twenty-seven", 1)].map(|(text, hunk)| {
        let hunk = &view.files[0].hunks[hunk];
        let at = hunk
            .lines
            .iter()
            .position(|line| line.text == text)
            .unwrap();
        (
            ids::diff_line(FILE, hunk.old_start, at),
            hunk.lines[at].new_line.unwrap(),
        )
    })
}

fn composed(shell: &gpui_kit::Entity<ade_ui::Shell>, cx: &mut VisualTestContext) -> String {
    shell.read_with(cx, |shell, cx| {
        shell
            .session()
            .read(cx)
            .composer()
            .read(cx)
            .value()
            .to_string()
    })
}

#[gpui_kit::test]
fn a_comment_moves_to_the_line_that_is_clicked_next_with_its_text(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let desk = desk(&shell, cx);
    let [(first, _), (second, line)] = two_places(&desk, cx);

    click(first.clone(), cx);
    typed(ids::COMMENT_INPUT, "say why", cx);
    click(second.clone(), cx);
    cx.update(|window, cx| window.input(" here", cx));
    frame(cx);
    click(ids::COMMENT_SEND, cx);
    assert_eq!(composed(&shell, cx), format!("@{FILE}:{line} say why here"));

    click(first.clone(), cx);
    typed(ids::COMMENT_INPUT, "never mind", cx);
    click(ids::COMMENT_CANCEL, cx);
    click(first, cx);
    cx.update(|window, _| {
        assert_eq!(window.find(ids::COMMENT_SEND).disabled(), Some(true));
    });
}

#[gpui_kit::test]
fn a_comment_stays_when_its_line_and_then_its_file_leave_the_diff(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let desk = desk(&shell, cx);
    let [_, (second, line)] = two_places(&desk, cx);
    click(second, cx);
    typed(ids::COMMENT_INPUT, "say", cx);

    let without = lines(30).replace("line 2\n", "line two\n");
    desk.write(cx, FILE, &without, 1);
    frame(cx);
    cx.update(|window, cx| {
        assert!(window.find(ids::COMMENT_BOX).visible());
        window.input(" why", cx);
    });
    frame(cx);

    desk.write(cx, "src/other.txt", "other\n", 1);
    desk.repo.write(FILE, &lines(30));
    desk.wait_for(cx, "the file to leave the diff", |view| {
        view.files.iter().all(|file| file.path != FILE)
    });
    frame(cx);
    cx.update(|window, cx| {
        assert!(window.find(ids::COMMENT_BOX).visible());
        window.input(" here", cx);
    });
    frame(cx);
    click(ids::COMMENT_SEND, cx);
    assert_eq!(composed(&shell, cx), format!("@{FILE}:{line} say why here"));
    cx.update(|window, _| assert!(window.try_find(ids::COMMENT_BOX).is_none()));
}

#[gpui_kit::test]
fn a_comment_waits_for_the_session_it_was_written_in(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let desk = desk(&shell, cx);
    let other = desk.start_another(cx);
    desk.open(desk.session, cx);
    let [(first, line), (second, _)] = two_places(&desk, cx);
    click(first, cx);
    typed(ids::COMMENT_INPUT, "say why", cx);

    desk.open(other, cx);
    cx.update(|window, _| assert!(window.try_find(ids::COMMENT_BOX).is_none()));
    click(second, cx);
    cx.update(|window, _| {
        assert_eq!(window.find(ids::COMMENT_SEND).disabled(), Some(true));
    });

    desk.open(desk.session, cx);
    click(ids::COMMENT_SEND, cx);
    assert_eq!(composed(&shell, cx), format!("@{FILE}:{line} say why"));
}

#[gpui_kit::test]
fn looking_at_an_ended_session_does_not_rewrite_it(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let desk = desk(&shell, cx);
    desk.write(cx, FILE, &lines(31), 1);
    let mut ended = TaskSession::new("Old work", "Do it", desk.repo.root.clone())
        .with_project(desk.project)
        .with_agent_status(AgentStatus::Done);
    ended.branch = Some("usta/old".to_owned());
    ended.diff = DiffStat {
        added: 40,
        removed: 2,
        files: 7,
    };
    ended.updated_at -= chrono::Duration::days(3);
    feed(
        &shell,
        cx,
        vec![BusEvent::Session(std::sync::Arc::new(ended.clone()))],
    );

    desk.open(ended.id, cx);
    desk.write(cx, "src/other.txt", "other\n", 1);
    frame(cx);

    let (kept, active) = desk.cockpit.read_with(cx, |cockpit, _| {
        let of = |id| TaskSession::clone(cockpit.state().session(id).unwrap());
        (of(ended.id), of(desk.session))
    });
    assert_eq!(kept, ended);
    assert_eq!(active.diff.files, 2, "the running session is still counted");
}
