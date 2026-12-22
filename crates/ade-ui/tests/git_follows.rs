#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::sync::Arc;

use ade_core::{AgentKind, BusEvent, PermissionMode, Project, SessionId, TaskSession};
use ade_ui::cockpit::{Cockpit, PanelTab};
use ade_ui::{Shell, ids};
use gpui_kit::test::TestWindowExt;
use gpui_kit::{Entity, TestAppContext, VisualTestContext};

use support::repo::{git, write};
use support::{cockpit, feed, frame, open, use_plain_shell, wait_until};

fn news(
    shell: &Entity<Shell>,
    cockpit: &Entity<Cockpit>,
    session: SessionId,
    cx: &mut VisualTestContext,
) {
    let mut known = cockpit.read_with(cx, |cockpit, _| {
        TaskSession::clone(cockpit.state().session(session).unwrap())
    });
    known.activity = Some("Ran a command".to_owned());
    known.touch();
    feed(shell, cx, vec![BusEvent::Session(Arc::new(known))]);
}

fn changed_files(
    cockpit: &Entity<Cockpit>,
    session: SessionId,
    cx: &mut VisualTestContext,
) -> Option<usize> {
    cockpit.read_with(cx, |cockpit, _| {
        let session = cockpit.state().session(session).unwrap();
        cockpit.git_of(session).map(|view| view.files.len())
    })
}

#[gpui_kit::test]
fn a_repository_made_during_the_session_is_noticed_and_followed(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    use_plain_shell(&shell, cx);
    ade_git::isolate();
    let folder = tempfile::tempdir().unwrap();
    let root = folder.path().canonicalize().unwrap();
    let cockpit = cockpit(&shell, cx);
    let session = cx.update(|window, cx| {
        cockpit.update(cx, |cockpit, cx| {
            let project = cockpit.register_project(Project::new("fresh", &root), cx);
            let session = cockpit
                .start_session(
                    project,
                    AgentKind::Shell,
                    PermissionMode::Default,
                    window,
                    cx,
                )
                .unwrap();
            cockpit.show_panel(PanelTab::Changes, cx);
            session
        })
    });
    frame(cx);
    news(&shell, &cockpit, session, cx);
    assert_eq!(changed_files(&cockpit, session, cx), None);

    git(&root, &["init", "--quiet"]);
    write(&root, "main.txt", "hello\n");
    news(&shell, &cockpit, session, cx);
    wait_until(cx, "the new repository to be noticed", |cx| {
        changed_files(&cockpit, session, cx) == Some(1)
    });
    cx.update(|window, _| assert!(window.find(ids::CHANGES_REVIEW).visible()));

    write(&root, "more.txt", "more\n");
    wait_until(cx, "an edit to show without other news", |cx| {
        changed_files(&cockpit, session, cx) == Some(2)
    });
}
