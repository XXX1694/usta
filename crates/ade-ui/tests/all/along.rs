use std::path::{Path, PathBuf};

use ade_core::SessionId;
use ade_git::INCLUDE_LIST;
use ade_ui::cockpit::{Along, Choices, SlotStart};
use ade_ui::{Shell, ids};
use gpui_kit::test::TestWindowExt;
use gpui_kit::{Entity, TestAppContext, VisualTestContext};

use crate::support::yard::{Desk, desk, quitting_agent};
use crate::support::{frame, open, wait_until};

const SECRET: &str = "KEY=not-for-the-window\n";

fn yard(shell: &Entity<Shell>, cx: &mut VisualTestContext) -> Desk {
    let desk = desk(shell, cx);
    desk.repo
        .write(".gitignore", "cache/\nsetup.log\n.env\n.env.local\n");
    desk.repo.commit_all("ignore the settings");
    for file in [".env", ".env.local"] {
        desk.repo.write(file, SECRET);
    }
    quitting_agent(shell, &desk.repo.base, cx);
    desk
}

fn starts(
    desk: &Desk,
    branch: &str,
    after: Option<SessionId>,
    cx: &mut VisualTestContext,
) -> (SessionId, PathBuf) {
    let wanted = SlotStart {
        project: desk.project,
        choices: Choices::default(),
        branch: branch.to_owned(),
        from: None,
        setup: false,
        task: None,
    };
    let starts = cx.update(|window, cx| {
        desk.cockpit
            .update(cx, |cockpit, cx| cockpit.start_in_slot(wanted, window, cx))
    });
    assert!(starts);
    desk.started(after, cx)
}

fn along(desk: &Desk, session: SessionId, cx: &mut VisualTestContext) -> Option<Along> {
    desk.cockpit
        .read_with(cx, |cockpit, _| cockpit.along(session).cloned())
}

fn asks(desk: &Desk, session: SessionId, cx: &mut VisualTestContext) {
    wait_until(cx, "the window to ask about the files", |cx| {
        along(desk, session, cx).is_some()
    });
    let names = [".env", ".env.local"].map(str::to_owned).to_vec();
    assert_eq!(along(desk, session, cx), Some(Along::Asks(names)));
}

fn presses(id: &'static str, cx: &mut VisualTestContext) {
    wait_until(cx, "the answer to be on the screen", |cx| {
        cx.update(|window, _| window.try_find(id).is_some())
    });
    cx.update(|window, cx| window.click(id, cx));
    frame(cx);
}

fn list_of(root: &Path) -> Option<String> {
    std::fs::read_to_string(root.join(INCLUDE_LIST)).ok()
}

#[gpui_kit::test]
fn files_that_stayed_are_brought_along_when_somebody_says_so(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let desk = yard(&shell, cx);
    let (one, folder) = starts(&desk, "usta/one", None, cx);
    asks(&desk, one, cx);
    assert_eq!(list_of(&desk.repo.root), None, "nothing is written unasked");
    assert!(!folder.join(".env").exists());

    presses(ids::SESSION_ALONG_MAIN, cx);
    wait_until(cx, "the files to come", |cx| {
        along(&desk, one, cx) == Some(Along::Here(Vec::new()))
    });
    let came = std::fs::read_to_string(folder.join(".env")).unwrap();
    assert_eq!(came, SECRET);
    let list = list_of(&desk.repo.root);
    assert_eq!(list.as_deref(), Some("/.env\n/.env.local\n"));
    presses(ids::SESSION_ALONG_MAIN, cx);
    assert_eq!(along(&desk, one, cx), None);

    let (_, second) = starts(&desk, "usta/two", Some(one), cx);
    assert!(second.join(".env.local").exists(), "the next one has them");
}

#[gpui_kit::test]
fn a_project_that_needs_no_files_is_asked_once(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let desk = yard(&shell, cx);
    let (one, _) = starts(&desk, "usta/one", None, cx);
    asks(&desk, one, cx);
    presses(ids::SESSION_ALONG_ALSO, cx);
    assert_eq!(along(&desk, one, cx), None);
    assert_eq!(list_of(&desk.repo.root), None);
    let answers = desk.home.path().join("files-left");
    let answer = answers.join(desk.project.to_string());
    wait_until(cx, "the answer to be kept", |_| answer.exists());

    let (two, _) = starts(&desk, "usta/two", Some(one), cx);
    for _ in 0..25 {
        frame(cx);
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
    assert_eq!(along(&desk, two, cx), None);
}

#[gpui_kit::test]
fn a_project_without_such_files_is_not_asked(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let desk = desk(&shell, cx);
    quitting_agent(&shell, &desk.repo.base, cx);
    let (one, _) = starts(&desk, "usta/one", None, cx);
    for _ in 0..25 {
        frame(cx);
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
    assert_eq!(along(&desk, one, cx), None);
}
