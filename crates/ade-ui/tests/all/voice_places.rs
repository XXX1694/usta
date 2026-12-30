use ade_core::SessionId;
use ade_project::{Kit, KitKind};
use ade_ui::ids;
use ade_ui::project::ProjectTab;
use gpui_kit::test::TestWindowExt;
use gpui_kit::{App, TestAppContext, VisualTestContext, Window};

use crate::support::ears::{Ears, holds, holds_now, lets_go, lets_go_now};
use crate::support::repo::lines;
use crate::support::review::{Desk, FILE, desk};
use crate::support::settings::{self, click, typed};
use crate::support::wakeups::pass;
use crate::support::{frame, open};

fn says(ears: &Ears, words: &str) {
    ears.says.lock().unwrap().replace_range(.., words);
}

fn before_it_is_heard(cx: &mut VisualTestContext, does: impl FnOnce(&mut Window, &mut App)) {
    cx.update(|window, cx| {
        lets_go_now(window, cx);
        does(window, cx);
    });
    cx.run_until_parked();
    pass(3, cx);
}

fn turns_to(desk: &Desk, session: SessionId, cx: &mut App) {
    desk.cockpit
        .update(cx, |cockpit, cx| cockpit.open_session(session, cx));
}

fn commits(desk: &Desk, cx: &mut VisualTestContext) -> String {
    click(ids::CHANGES_COMMIT, cx);
    desk.wait_for_git(cx);
    desk.repo.git(&["log", "-1", "--format=%s"])
}

fn can_commit(cx: &mut VisualTestContext) -> bool {
    cx.update(|window, _| window.find(ids::CHANGES_COMMIT).disabled() != Some(true))
}

#[gpui_kit::test]
fn a_key_held_in_the_next_field_while_the_last_words_are_recognized_speaks_there(
    cx: &mut TestAppContext,
) {
    let (shell, cx) = open(cx, None);
    let desk = settings::desk(&shell, |_| {}, cx);
    desk.show(ProjectTab::Kit, cx);
    let ears = Ears::on(cx);
    desk.view.update_in(cx, |view, window, cx| {
        view.new_kit_item(KitKind::Agent, window, cx);
    });
    frame(cx);
    typed(ids::KIT_NAME, "release-notes", cx);
    typed(ids::KIT_DESCRIPTION, "Writes", cx);
    says(&ears, "release notes.");
    holds(cx);
    before_it_is_heard(cx, |window, cx| {
        window.click(ids::KIT_BODY, cx);
        holds_now(window, cx);
    });
    says(&ears, "List what changed.");
    lets_go(cx);
    assert_eq!(ears.asked.lock().unwrap().len(), 2);
    click(ids::KIT_SAVE, cx);
    let kit = Kit::of_project(desk.folder.path());
    let agent = kit.read(KitKind::Agent, "release-notes").unwrap();
    assert_eq!(agent.description, "Writes release notes.");
    assert_eq!(agent.body.trim(), "List what changed.");
}

#[gpui_kit::test]
fn words_for_one_agent_do_not_come_into_the_form_of_the_next(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let desk = settings::desk(&shell, |_| {}, cx);
    desk.show(ProjectTab::Kit, cx);
    let ears = Ears::on(cx);
    let form = |cx: &mut VisualTestContext| {
        desk.view.update_in(cx, |view, window, cx| {
            view.new_kit_item(KitKind::Agent, window, cx);
        });
    };
    form(cx);
    frame(cx);
    typed(ids::KIT_BODY, "One", cx);
    says(&ears, "for the first.");
    holds(cx);
    before_it_is_heard(cx, |window, cx| {
        desk.view.update(cx, |view, cx| {
            view.new_kit_item(KitKind::Agent, window, cx);
        });
    });
    typed(ids::KIT_NAME, "second", cx);
    typed(ids::KIT_DESCRIPTION, "Another one.", cx);
    typed(ids::KIT_BODY, "Two", cx);
    click(ids::KIT_SAVE, cx);
    let kit = Kit::of_project(desk.folder.path());
    let agent = kit.read(KitKind::Agent, "second").unwrap();
    assert_eq!(agent.body.trim(), "Two");
}

#[gpui_kit::test]
fn a_message_said_for_one_session_waits_for_it(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let desk = desk(&shell, cx);
    let ears = Ears::on(cx);
    let other = desk.start_another(cx);
    desk.open(desk.session, cx);
    desk.write(cx, FILE, &lines(31), 1);
    typed(ids::CHANGES_MESSAGE, "Reword", cx);
    says(&ears, "the notes");
    holds(cx);
    before_it_is_heard(cx, |_, cx| turns_to(&desk, other, cx));
    assert_eq!(ears.asked.lock().unwrap().len(), 1);
    assert!(!can_commit(cx), "the other session has no message");
    desk.open(desk.session, cx);
    assert_eq!(commits(&desk, cx), "Reword the notes");
}

#[gpui_kit::test]
fn a_comment_said_for_one_session_waits_for_it(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let desk = desk(&shell, cx);
    let ears = Ears::on(cx);
    let other = desk.start_another(cx);
    desk.open(desk.session, cx);
    let view = desk.write(cx, FILE, &lines(31), 1);
    let hunk = &view.files[0].hunks[0];
    let at = hunk.lines.iter().position(|line| line.text == "line 31");
    let row = ids::diff_line(FILE, hunk.old_start, at.unwrap());
    click(row.clone(), cx);
    typed(ids::COMMENT_INPUT, "say", cx);
    says(&ears, "why");
    holds(cx);
    before_it_is_heard(cx, |_, cx| turns_to(&desk, other, cx));
    assert!(cx.update(|window, _| window.try_find(ids::COMMENT_BOX).is_none()));
    click(row, cx);
    let is_empty = cx.update(|window, _| window.find(ids::COMMENT_SEND).disabled());
    assert_eq!(is_empty, Some(true), "nothing was said for this one");
    desk.open(desk.session, cx);
    click(ids::COMMENT_SEND, cx);
    let composed = shell.read_with(cx, |shell, cx| {
        let composer = shell.session().read(cx).composer().read(cx);
        composer.value().to_string()
    });
    assert_eq!(composed, format!("@{FILE}:31 say why"));
}
