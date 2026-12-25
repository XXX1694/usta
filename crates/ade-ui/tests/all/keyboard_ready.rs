use ade_core::AgentStatus;
use ade_ui::ids;
use ade_ui::{layout_memory, new_session};
use gpui_kit::test::TestWindowExt;
use gpui_kit::{TestAppContext, VisualTestContext, px, size};

use crate::support::agent::settle;
use crate::support::keys::{bind, press};
use crate::support::review;
use crate::support::settings::{click, typed};
use crate::support::yard::{branch_of, desk};
use crate::support::{feed, frame, open, use_fake_agent, wait_until, world};

fn written(shell: &gpui_kit::Entity<ade_ui::Shell>, cx: &mut VisualTestContext) -> String {
    shell.read_with(cx, |shell, cx| {
        let composer = shell.session().read(cx).composer().read(cx);
        composer.value().to_string()
    })
}

fn write(text: &str, cx: &mut VisualTestContext) {
    cx.update(|window, cx| window.input(text, cx));
    frame(cx);
}

#[gpui_kit::test]
fn the_first_session_that_is_opened_can_be_written_to_at_once(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let (_, running, _, events) = world();
    feed(&shell, cx, events);
    click(ids::sidebar_session(running.id), cx);
    write("ship it", cx);
    assert_eq!(written(&shell, cx), "ship it");
}

#[gpui_kit::test]
fn a_session_opened_from_home_can_be_written_to_at_once(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let (_, running, _, events) = world();
    feed(&shell, cx, events);
    frame(cx);
    click(ids::home_card(running.id), cx);
    write("ship it", cx);
    assert_eq!(written(&shell, cx), "ship it");
}

#[gpui_kit::test]
fn a_session_opened_over_a_text_leaves_the_keyboard_there(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let desk = review::desk(&shell, cx);
    let other = desk.start_another(cx);
    bind(&shell, cx);
    cx.simulate_resize(size(px(1440.), px(900.)));
    settle(cx);
    desk.open(desk.session, cx);
    desk.edit(cx);
    click(ids::CHANGES_MESSAGE, cx);
    write("Reword", cx);
    click(ids::sidebar_session(other), cx);
    write("it", cx);
    assert_eq!(written(&shell, cx), "", "the commit still has the keyboard");
}

#[gpui_kit::test]
fn a_session_in_a_new_worktree_can_be_written_to_at_once(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let desk = desk(&shell, cx);
    use_fake_agent(&shell, &desk.repo.base, cx);
    bind(&shell, cx);
    let cockpit = desk.cockpit.clone();
    cx.update(|window, cx| new_session::open(&cockpit, Some(desk.project), window, cx));
    wait_until(cx, "the project to be known as a repository", |cx| {
        cx.update(|window, _| window.try_find(ids::NEW_SESSION_PLACE).is_some())
    });
    cx.update(|window, cx| window.within(ids::NEW_SESSION_PLACE_TABS).click(1usize, cx));
    frame(cx);
    typed(ids::NEW_SESSION_BRANCH, "usta/page", cx);
    press(cx, "enter");
    desk.started(None, cx);
    frame(cx);
    write("make the page dark", cx);
    assert_eq!(written(&shell, cx), "make the page dark");
    let status = cockpit.read_with(cx, |cockpit, _| {
        cockpit.selected_session().unwrap().agent_status
    });
    assert_eq!(status, AgentStatus::Idle);
}

#[gpui_kit::test]
fn a_second_session_in_a_worktree_is_two_keys(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let desk = desk(&shell, cx);
    use_fake_agent(&shell, &desk.repo.base, cx);
    let cockpit = bind(&shell, cx);
    cockpit.update(cx, |cockpit, cx| cockpit.open_project(desk.project, cx));
    frame(cx);

    press(cx, "cmd-n");
    wait_until(cx, "the project to be known as a repository", |cx| {
        cx.update(|window, _| window.try_find(ids::NEW_SESSION_PLACE).is_some())
    });
    cx.update(|window, cx| window.within(ids::NEW_SESSION_PLACE_TABS).click(1usize, cx));
    frame(cx);
    press(cx, "enter");
    let (first, folder) = desk.started(None, cx);
    let branch = branch_of(&folder);
    assert!(branch.starts_with("task/"), "{branch}");

    press(cx, "cmd-n");
    press(cx, "enter");
    let (_, next) = desk.started(Some(first), cx);
    let next = branch_of(&next);
    let day = |branch: &str| branch.rsplit_once('-').map(|(day, _)| day.to_owned());
    assert_eq!(day(&next), day(&branch));
    assert_ne!(next, branch, "each session has letters of its own");
}

#[gpui_kit::test]
fn a_session_in_the_folder_is_remembered_too(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let desk = desk(&shell, cx);
    use_fake_agent(&shell, &desk.repo.base, cx);
    let cockpit = bind(&shell, cx);
    cx.update(|_, cx| {
        layout_memory::change(cx, |kept| kept.in_worktrees = vec![desk.project]);
    });
    cockpit.update(cx, |cockpit, cx| cockpit.open_project(desk.project, cx));
    frame(cx);
    press(cx, "cmd-n");
    wait_until(cx, "the project to be known as a repository", |cx| {
        cx.update(|window, _| window.try_find(ids::NEW_SESSION_BRANCH).is_some())
    });
    cx.update(|window, cx| window.within(ids::NEW_SESSION_PLACE_TABS).click(0usize, cx));
    frame(cx);
    press(cx, "enter");
    let kept = cx.update(|_, cx| layout_memory::current(cx).in_worktrees);
    assert!(kept.is_empty());
}
