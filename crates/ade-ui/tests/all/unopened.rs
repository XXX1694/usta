use std::fs;

use ade_core::Project;
use ade_ui::ids;
use gpui_kit::TestAppContext;

use crate::queue_form::{opens_the_form, paused_queue_of, tasks};
use crate::support::keys::press;
use crate::support::pointer::bounds;
use crate::support::settings::click;
use crate::support::stored::Stand;
use crate::support::wakeups::{UNTIL_IT_STANDS, pass};
use crate::support::{use_fake_agent, wait_until};

const NOBODY_TRUSTED: &str = r#"{"hasCompletedOnboarding":true,"projects":{}}"#;

fn a_shop_of_its_own(stand: &Stand) -> Project {
    let folder = stand.folder.path().join("shop");
    fs::create_dir(&folder).unwrap();
    Project::new("shop", folder)
}

#[gpui_kit::test]
fn a_project_nobody_opened_claude_in_says_so_before_the_night(cx: &mut TestAppContext) {
    let (stand, cx) = paused_queue_of(a_shop_of_its_own, cx);
    let _agent = use_fake_agent(&stand.shell, stand.folder.path(), cx);
    opens_the_form(&stand, cx);
    assert!(bounds(cx, ids::NEW_TASK_OPENS_CLAUDE).is_none());
    press(cx, "escape");
    pass(UNTIL_IT_STANDS, cx);

    let config = stand.folder.path().join("claude.json");
    fs::write(&config, NOBODY_TRUSTED).unwrap();
    let cockpit = stand.cockpit.clone();
    cockpit.update(cx, |it, _| it.read_greetings_from(Some(config)));
    opens_the_form(&stand, cx);
    wait_until(cx, "the form to say that nobody opened Claude", |cx| {
        bounds(cx, ids::NEW_TASK_OPENS_CLAUDE).is_some()
    });
    cx.simulate_input("Count swims in metres");
    pass(UNTIL_IT_STANDS, cx);
    click(ids::NEW_TASK_OPENS_CLAUDE, cx);
    pass(UNTIL_IT_STANDS, cx);
    assert!(
        bounds(cx, ids::NEW_TASK_FORM).is_none(),
        "Claude is in front"
    );
    let sessions = cockpit.read_with(cx, |it, _| it.state().sessions().len());
    assert_eq!(sessions, 1);
    assert!(tasks(&stand, cx).is_empty(), "nothing went into the queue");

    opens_the_form(&stand, cx);
    press(cx, "enter");
    wait_until(cx, "the text to have waited", |cx| {
        tasks(&stand, cx).len() == 1
    });
    assert_eq!(tasks(&stand, cx)[0].text, "Count swims in metres");
}
