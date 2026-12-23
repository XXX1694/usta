#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::time::Duration;

use ade_core::{AgentKind, Project};
use ade_ui::cockpit::Choices;
use ade_ui::ids;
use gpui_kit::TestAppContext;

use support::failing::{Stage, shows};
use support::mac::{known_to_macos, until};
use support::{agent_screen, frame, wait_until};

const LISTENS: &str = r#"#!/bin/sh
stage="$(dirname "$0")"
echo ready
while IFS= read -r said; do printf '%s\n' "$said" | cat -v >> "$stage/typed"; done
"#;

#[gpui_kit::test]
fn an_agent_without_hooks_takes_one_message_after_the_other(cx: &mut TestAppContext) {
    let stage = Stage::new("rest\n");
    stage
        .mac
        .link("bin/codex", &known_to_macos("codex", LISTENS));
    let (desk, cx) = stage.opens(cx);
    let id = cx.update(|window, cx| {
        desk.cockpit.update(cx, |cockpit, cx| {
            let project = Project::new("harbor_app", stage.folder.path());
            let project = cockpit.register_project(project, cx);
            let choices = Choices::default().of(AgentKind::Codex);
            cockpit.start_session(project, choices, window, cx).unwrap()
        })
    });
    wait_until(cx, "the agent", |cx| {
        agent_screen(&desk.shell, id, cx).contains("ready")
    });
    desk.says("fix the total", cx);
    until(cx, "the first message", |_| stage.typed().len() == 1);
    cx.executor().advance_clock(Duration::from_secs(7));
    frame(cx);
    desk.says("then add tests", cx);
    until(cx, "the second message", |_| stage.typed().len() == 2);
    assert_eq!(stage.typed(), ["fix the total", "then add tests"]);
    assert!(!shows(ids::queued(id, 0), cx) && !shows(ids::SESSION_NOTICE, cx));
}
