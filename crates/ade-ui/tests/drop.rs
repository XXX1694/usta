#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::path::PathBuf;

use ade_ui::{Shell, ids};
use gpui_kit::test::TestWindowExt;
use gpui_kit::{
    ElementId, Entity, ExternalPaths, FileDropEvent, TestAppContext, VisualTestContext,
};

use support::{feed, open, open_session, world};

const SHOT: &str = "/Users/me/Desktop/Screenshot 2026-12-20 at 10.15.02.png";

fn drop_on(cx: &mut VisualTestContext, target: impl Into<ElementId>, paths: Vec<PathBuf>) {
    let target = target.into();
    let spot = cx.update(|window, _| window.find(target).bounds().center());
    cx.simulate_event(FileDropEvent::Entered {
        position: spot,
        paths: ExternalPaths(paths.into()),
    });
    cx.simulate_event(FileDropEvent::Pending { position: spot });
    cx.simulate_event(FileDropEvent::Submit { position: spot });
}

fn written(shell: &Entity<Shell>, cx: &mut VisualTestContext) -> String {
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
fn a_screenshot_dropped_on_the_message_box_is_mentioned_there(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let (project, running, _, events) = world();
    feed(&shell, cx, events);
    open_session(&shell, cx, running.id);

    drop_on(
        cx,
        ids::COMPOSER,
        vec![project.root.join("lib/main.dart"), PathBuf::from(SHOT)],
    );

    assert_eq!(written(&shell, cx), format!("@lib/main.dart \"{SHOT}\" "));
}

#[gpui_kit::test]
fn a_file_dropped_anywhere_on_the_chat_lands_in_the_message_box(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let (project, running, _, events) = world();
    feed(&shell, cx, events);
    open_session(&shell, cx, running.id);

    drop_on(cx, ids::SESSION_BLANK, vec![project.root.join("README.md")]);

    assert_eq!(written(&shell, cx), "@README.md ");
}
