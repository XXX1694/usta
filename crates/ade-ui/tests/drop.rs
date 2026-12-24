#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::path::PathBuf;

use ade_core::SessionId;
use ade_ui::cockpit::PanelTab;
use ade_ui::{Shell, ids};
use gpui_kit::test::TestWindowExt;
use gpui_kit::{
    Entity, ExternalPaths, FileDropEvent, TestAppContext, VisualTestContext, point, px, size,
};

use support::agent::written;
use support::pointer::{bounds, drop_on};
use support::wakeups::{UNTIL_IT_STANDS, pass};
use support::{
    agent_screen, cockpit, feed, frame, open, open_session, use_fake_agent, wait_until, world,
};

const SHOT: &str = "/Users/me/Desktop/Screenshot 2026-12-20 at 10.15.02.png";

struct Chat<'a> {
    shell: Entity<Shell>,
    id: SessionId,
    root: PathBuf,
    cx: &'a mut VisualTestContext,
}

fn chat(cx: &mut TestAppContext) -> Chat<'_> {
    let (shell, cx) = open(cx, None);
    cx.simulate_resize(size(px(1440.), px(900.)));
    let (project, running, _, events) = world();
    feed(&shell, cx, events);
    open_session(&shell, cx, running.id);
    Chat {
        shell,
        id: running.id,
        root: project.root,
        cx,
    }
}

impl Chat<'_> {
    fn attached(&mut self) -> Vec<PathBuf> {
        let view = self
            .shell
            .read_with(self.cx, |shell, _| shell.session().clone());
        view.read_with(self.cx, |view, _| view.attached(self.id))
    }

    fn message(&mut self) -> String {
        let view = self
            .shell
            .read_with(self.cx, |shell, _| shell.session().clone());
        view.read_with(self.cx, |view, cx| view.message(cx))
    }

    fn shows(&mut self, id: &'static str) -> bool {
        self.cx
            .update(|window, _| window.try_find(id).is_some_and(|found| found.visible()))
    }

    fn hovers(&mut self, x: f32, y: f32, files: Vec<PathBuf>) {
        let position = point(px(x), px(y));
        let paths = ExternalPaths(files.into());
        self.cx
            .simulate_event(FileDropEvent::Entered { position, paths });
        self.cx.simulate_event(FileDropEvent::Pending { position });
        pass(UNTIL_IT_STANDS, self.cx);
    }
}

#[gpui_kit::test]
fn dropped_files_stand_above_the_words_and_go_with_them(cx: &mut TestAppContext) {
    let mut chat = chat(cx);
    let files = vec![chat.root.join("lib/main.dart"), PathBuf::from(SHOT)];
    drop_on(chat.cx, ids::COMPOSER, files.clone());
    pass(UNTIL_IT_STANDS, chat.cx);
    assert_eq!(chat.attached(), files);
    assert!(chat.shows(ids::SHELF));
    assert_eq!(written(&chat.shell, chat.cx), "", "no path in the words");

    chat.cx.update(|window, cx| window.input("why?", cx));
    assert_eq!(
        chat.message(),
        format!("why?\n\n@\"lib/main.dart\"\n@\"{SHOT}\"")
    );
    drop_on(chat.cx, ids::COMPOSER, files.clone());
    assert_eq!(chat.attached(), files, "the same file is there once");
}

#[gpui_kit::test]
fn the_whole_window_takes_a_file_and_says_so_first(cx: &mut TestAppContext) {
    let mut chat = chat(cx);
    let shot = vec![PathBuf::from(SHOT)];
    for (x, y) in [(700., 300.), (100., 500.), (1300., 300.)] {
        chat.hovers(x, y, shot.clone());
        assert!(chat.shows(ids::SHELF_LANDING), "at {x}, {y}");
        chat.cx.simulate_event(FileDropEvent::Exited);
        pass(UNTIL_IT_STANDS, chat.cx);
        assert!(!chat.shows(ids::SHELF_LANDING), "it went away");
        assert!(chat.attached().is_empty());
    }
    chat.hovers(1300., 300., shot.clone());
    let position = point(px(1300.), px(300.));
    chat.cx.simulate_event(FileDropEvent::Submit { position });
    frame(chat.cx);
    assert_eq!(chat.attached(), shot);
    assert!(!chat.shows(ids::SHELF_LANDING));
}

#[gpui_kit::test]
fn a_file_dropped_after_typing_is_not_lost(cx: &mut TestAppContext) {
    let mut chat = chat(cx);
    support::agent::write(chat.cx, "look here", "");
    chat.cx.simulate_keystrokes("shift-right");
    let file = chat.root.join("cart.js");
    drop_on(chat.cx, ids::SESSION_BLANK, vec![file.clone()]);
    assert_eq!(chat.attached(), [file]);
    chat.cx.update(|window, cx| window.input(" please", cx));
    assert_eq!(chat.message(), "look here please\n\n@\"cart.js\"");
}

#[gpui_kit::test]
fn a_comment_on_a_line_stays_words(cx: &mut TestAppContext) {
    let mut chat = chat(cx);
    let id = chat.id;
    cockpit(&chat.shell, chat.cx).update(chat.cx, |view, cx| {
        view.offer_draft(id, "@src/lib.rs:4 rename this".to_owned(), cx);
    });
    frame(chat.cx);
    chat.cx
        .update(|window, cx| window.input(" and test it", cx));
    assert_eq!(
        written(&chat.shell, chat.cx),
        "@src/lib.rs:4 rename this and test it"
    );
    assert!(chat.attached().is_empty());
}

#[gpui_kit::test]
fn a_file_dropped_on_a_terminal_is_written_there(cx: &mut TestAppContext) {
    let folder = tempfile::tempdir().unwrap();
    let (shell, cx) = open(cx, None);
    cx.simulate_resize(size(px(1440.), px(900.)));
    use_fake_agent(&shell, folder.path(), cx);
    let (cockpit, id) = support::agent::ready(&shell, folder.path(), cx);
    cx.update(|window, cx| {
        cockpit.update(cx, |cockpit, cx| cockpit.show_agent_terminal(window, cx));
    });
    frame(cx);
    assert_eq!(
        cockpit.read_with(cx, |cockpit, _| cockpit.panel_tab()),
        PanelTab::Terminal
    );
    let tabs = bounds(cx, ids::TERMINAL_TABS).unwrap();
    let position = point(tabs.center().x, tabs.bottom() + px(200.));
    let paths = ExternalPaths(vec![PathBuf::from("/a/it's here.png")].into());
    cx.simulate_event(FileDropEvent::Entered { position, paths });
    cx.simulate_event(FileDropEvent::Pending { position });
    frame(cx);
    cx.update(|window, _| assert!(window.try_find(ids::SHELF_LANDING).is_none()));
    cx.simulate_event(FileDropEvent::Submit { position });
    wait_until(cx, "the path to be written", |cx| {
        agent_screen(&shell, id, cx).contains(r"'/a/it'\''s here.png'")
    });
    let view = shell.read_with(cx, |shell, _| shell.session().clone());
    assert!(view.read_with(cx, |view, _| view.attached(id)).is_empty());
}
