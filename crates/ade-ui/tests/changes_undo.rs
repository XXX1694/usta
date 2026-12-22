#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::sync::Arc;

use ade_core::{AgentKind, PermissionMode, Project, SessionId};
use ade_ui::cockpit::{Cockpit, GitAction, GitView, PanelTab};
use ade_ui::{Shell, ids, toasts};
use gpui_kit::test::TestWindowExt;
use gpui_kit::{Entity, TestAppContext, VisualTestContext};

use support::repo::{Repo, lines};
use support::{cockpit, frame, open, use_plain_shell, wait_until};

const FILE: &str = "src/notes.txt";

fn edited() -> String {
    lines(30).replace("line 2\n", "line two\n")
}

fn reverted(
    shell: &Entity<Shell>,
    cx: &mut VisualTestContext,
) -> (Repo, Entity<Cockpit>, SessionId) {
    use_plain_shell(shell, cx);
    let repo = Repo::new();
    repo.write(FILE, &lines(30));
    repo.commit_all("notes");
    repo.write(FILE, &edited());
    let cockpit = cockpit(shell, cx);
    let session = cx.update(|window, cx| {
        cockpit.update(cx, |cockpit, cx| {
            let project = cockpit.register_project(Project::new("harbor", &repo.root), cx);
            let session = cockpit
                .start_session(
                    project,
                    AgentKind::Shell,
                    PermissionMode::Default,
                    window,
                    cx,
                )
                .expect("the project exists, so the session starts");
            cockpit.show_panel(PanelTab::Changes, cx);
            session
        })
    });
    let view = |cx: &mut VisualTestContext| -> Option<Arc<GitView>> {
        cockpit.read_with(cx, |cockpit, _| {
            cockpit.git_of(cockpit.state().session(session)?).cloned()
        })
    };
    wait_until(cx, "the edit to show", |cx| {
        view(cx).is_some_and(|view| !view.files.is_empty())
    });
    let file = view(cx).unwrap().files[0].clone();
    cockpit.update(cx, |cockpit, cx| {
        cockpit.git_act(session, GitAction::RevertHunk { file, hunk: 0 }, cx)
    });
    wait_until(cx, "the hunk to be reverted", |cx| {
        cx.update(|window, _| window.try_find(ids::CHANGES_UNDO).is_some())
    });
    assert_eq!(repo.read(FILE), lines(30));
    (repo, cockpit, session)
}

#[gpui_kit::test]
fn undo_on_the_note_brings_the_reverted_text_back(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let (repo, _, _) = reverted(&shell, cx);

    cx.update(|window, cx| window.click(ids::CHANGES_UNDO, cx));

    wait_until(cx, "the text to come back", |_| repo.read(FILE) == edited());
    wait_until(cx, "the note to lose its undo", |cx| {
        cx.update(|window, _| window.try_find(ids::CHANGES_UNDO).is_none())
    });
    frame(cx);
    cx.update(|_, cx| assert!(toasts::shown(cx).is_empty()));
}

#[gpui_kit::test]
fn an_undo_that_no_longer_fits_says_so_and_leaves_the_file(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let (repo, _, _) = reverted(&shell, cx);
    let since = lines(30).replace("line 2\n", "written since\n");
    repo.write(FILE, &since);

    cx.update(|window, cx| window.click(ids::CHANGES_UNDO, cx));

    wait_until(cx, "the failure to be said", |cx| {
        cx.update(|_, cx| !toasts::shown(cx).is_empty())
    });
    assert_eq!(repo.read(FILE), since);
}
