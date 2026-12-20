#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::sync::Arc;

use ade_core::{AgentKind, PermissionMode, Project, SessionId};
use ade_ui::cockpit::{Cockpit, GitView, PanelTab};
use ade_ui::{Shell, ids};
use gpui_kit::test::TestWindowExt;
use gpui_kit::{
    App, Entity, Modifiers, MouseButton, MouseDownEvent, MouseUpEvent, Pixels, PlatformInput,
    Point, TestAppContext, VisualTestContext, Window,
};

use support::repo::{Repo, lines};
use support::{cockpit, frame, open, use_plain_shell, wait_until};

const FILE: &str = "src/notes.txt";

struct Desk {
    repo: Repo,
    cockpit: Entity<Cockpit>,
    session: SessionId,
}

impl Desk {
    fn view(&self, cx: &mut VisualTestContext) -> Option<Arc<GitView>> {
        self.cockpit.read_with(cx, |cockpit, _| {
            let session = cockpit.state().session(self.session)?;
            cockpit.git_of(session).cloned()
        })
    }

    fn hunks(&self, cx: &mut VisualTestContext) -> usize {
        self.view(cx)
            .and_then(|view| view.files.first().map(|file| file.hunks.len()))
            .unwrap_or_default()
    }

    fn newer_reading(&self, cx: &mut VisualTestContext) -> GitView {
        let known = self.view(cx).unwrap();
        GitView {
            files: ade_git::changes(&self.repo.root).unwrap(),
            ..GitView::clone(&known)
        }
    }
}

fn press_and_release(at: Point<Pixels>, window: &mut Window, cx: &mut App) {
    window.dispatch_event(
        PlatformInput::MouseDown(MouseDownEvent {
            button: MouseButton::Left,
            position: at,
            modifiers: Modifiers::default(),
            click_count: 1,
            first_mouse: false,
        }),
        cx,
    );
    window.dispatch_event(
        PlatformInput::MouseUp(MouseUpEvent {
            button: MouseButton::Left,
            position: at,
            modifiers: Modifiers::default(),
            click_count: 1,
        }),
        cx,
    );
}

fn desk(shell: &Entity<Shell>, cx: &mut VisualTestContext) -> Desk {
    use_plain_shell(shell, cx);
    let repo = Repo::new();
    repo.write(FILE, &lines(30));
    repo.commit_all("notes");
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
    frame(cx);
    let desk = Desk {
        repo,
        cockpit,
        session,
    };
    wait_until(cx, "the repository to be read", |cx| {
        desk.view(cx).is_some()
    });
    desk
}

#[gpui_kit::test]
fn revert_takes_back_the_change_that_was_on_screen_when_it_was_clicked(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let desk = desk(&shell, cx);
    let seen = lines(30).replace("line 20\n", "line twenty\n");
    desk.repo.write(FILE, &seen);
    wait_until(cx, "the change to be drawn", |cx| desk.hunks(cx) == 1);
    let drawn = desk.view(cx).unwrap().files[0].hunks[0].old_start;
    cx.update(|window, _| assert!(window.find(ids::hunk_revert(FILE, drawn)).visible()));

    desk.repo
        .write(FILE, &seen.replace("line 2\n", "line two\n"));
    let newer = desk.newer_reading(cx);
    assert_eq!(newer.files[0].hunks.len(), 2);
    cx.update(|window, cx| {
        let button = window.find(ids::hunk_revert(FILE, drawn)).bounds().center();
        desk.cockpit.update(cx, |cockpit, cx| {
            cockpit.git_read(&desk.repo.root, Ok(newer), cx);
        });
        press_and_release(button, window, cx);
    });

    wait_until(cx, "git to answer the click", |cx| {
        let answered = desk
            .cockpit
            .read_with(cx, |cockpit, _| cockpit.git_note(desk.session).is_some());
        answered
            && !desk
                .cockpit
                .read_with(cx, |cockpit, _| cockpit.git_busy(desk.session))
    });
    let text = desk.repo.read(FILE);
    assert!(
        text.contains("line two\n"),
        "the change above, which was never on screen, stays"
    );
    assert!(
        text.contains("line 20\n") && !text.contains("line twenty"),
        "the change that was clicked is the one taken back"
    );
}
