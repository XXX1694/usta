#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use ade_core::{Cause, time};
use chrono::TimeDelta;
use gpui_kit::{TestAppContext, VisualTestContext};

use support::failing::{Desk, Stage, headline, offers};
use support::mac::until;
use support::wait_until;

const LONG: i64 = 40;

fn ends_late(stage: &Stage, scene: &str, desk: &Desk, cx: &mut VisualTestContext) -> Cause {
    stage.plays(&format!(
        "while [ ! -f \"$stage/go\" ]; do sleep 0.02; done; rm -f \"$stage/go\"\n{scene}"
    ));
    let begun = time::now();
    time::hold(begun);
    let before = stage.runs().len();
    let id = desk.begins(stage.folder.path(), cx);
    wait_until(cx, "the program", |_| stage.runs().len() > before);
    time::hold(begun + TimeDelta::seconds(LONG));
    stage.mac.write("bin/go", "");
    desk.is_in_trouble(id, cx).cause
}

#[gpui_kit::test]
fn how_long_it_took_does_not_change_why_a_start_failed(cx: &mut TestAppContext) {
    let stage = Stage::new("rest\n");
    let (desk, cx) = stage.opens(cx);
    let config = stage.config(false);
    desk.cockpit
        .update(cx, |cockpit, _| cockpit.read_greetings_from(Some(config)));

    let no = "echo 'Trust this folder?'; echo \"Claude Code didn't start because this folder isn't trusted.\"; exit 1\n";
    assert_eq!(ends_late(&stage, no, &desk, cx), Cause::FolderRefused);
    assert_eq!(offers(cx), "Start again");

    let gone = "echo 'zsh: command not found: claude' >&2; exit 127\n";
    assert_eq!(ends_late(&stage, gone, &desk, cx), Cause::NotInstalled);

    let broken = "echo 'error: native binary not installed' >&2; exit 1\n";
    assert_eq!(ends_late(&stage, broken, &desk, cx), Cause::NotStarted);
    until(cx, "the reason", |cx| {
        headline(cx) == "Claude Code did not start"
    });
}
