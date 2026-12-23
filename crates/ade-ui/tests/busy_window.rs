#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use ade_core::{PermissionMode, Project, time};
use ade_ui::cockpit::{Choices, Link};
use chrono::TimeDelta;
use gpui_kit::TestAppContext;

use support::failing::Stage;
use support::{frame, wait_until};

#[gpui_kit::test]
fn an_agent_that_speaks_before_a_busy_window_looks_is_heard(cx: &mut TestAppContext) {
    let launched = time::now();
    time::hold(launched);
    let stage = Stage::new(
        "while [ ! -f \"$stage/go\" ]; do sleep 0.02; done\nstart; hear; prompt; answer Done; rest\n",
    );
    let (desk, cx) = stage.opens(cx);
    let id = cx.update(|window, cx| {
        desk.cockpit.update(cx, |cockpit, cx| {
            let project = Project::new("harbor_app", stage.folder.path());
            let project = cockpit.register_project(project, cx);
            let choices = Choices::default().with_mode(PermissionMode::Default);
            cockpit.start_session(project, choices, window, cx).unwrap()
        })
    });

    time::hold(launched + TimeDelta::seconds(4));
    frame(cx);
    time::hold(launched + TimeDelta::seconds(1));
    stage.mac.write("bin/go", "");
    wait_until(cx, "the first sign of life", |cx| {
        desk.session(id, cx).heard_at.is_some()
    });
    let link = desk.cockpit.read_with(cx, |cockpit, _| {
        cockpit.agent_link(cockpit.state().session(id).unwrap())
    });
    assert_eq!(link, Link::Heard, "the window was late, not the agent");
    desk.says("fix the total", cx);
    wait_until(cx, "the message to arrive", |_| stage.typed().len() == 1);
}
