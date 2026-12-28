use ade_ui::ids;
use gpui_kit::TestAppContext;
use gpui_kit::test::TestWindowExt;

use crate::first_run::{arrive, choose, click, opened, ready_mac, shows, web_shop};
use crate::support::agent::written;
use crate::support::mac::until;
use crate::support::{agent_says, agent_screen, frame};

#[gpui_kit::test]
fn an_example_lands_in_the_message_box_and_is_not_sent(cx: &mut TestAppContext) {
    let mac = ready_mac();
    let folder = web_shop();
    let (shell, cockpit, cx) = arrive(&mac, cx);
    choose(folder.path(), cx);
    until(cx, "the examples", |cx| shows(cx, ids::first_task(0)));
    let id = opened(&cockpit, cx).unwrap();
    until(cx, "the agent", |cx| {
        agent_screen(&shell, id, cx).contains("ready")
    });
    let mode = cockpit.read_with(cx, |cockpit, _| {
        cockpit.state().session(id).unwrap().permission_mode
    });
    agent_says(&shell, cx, id, mode);

    assert!(
        !shows(cx, ids::COMPOSER_BEGINS),
        "an empty box asks nothing"
    );
    click(cx, ids::first_task(1));
    until(cx, "the word about Enter", |cx| {
        shows(cx, ids::COMPOSER_BEGINS)
    });
    let site = written(&shell, cx);
    assert!(site.contains("Open the site"), "{site}");
    click(cx, ids::first_task(0));
    let explain = written(&shell, cx);
    assert!(
        explain.starts_with("Explain what this project does"),
        "{explain}"
    );
    assert!(!explain.contains("Open the site"), "one example at a time");

    cockpit.read_with(cx, |cockpit, _| {
        let timeline = cockpit.state().timeline(id);
        assert!(timeline.is_none_or(|timeline| timeline.items().is_empty()));
    });
    assert!(!agent_screen(&shell, id, cx).contains("Explain"));
}

#[gpui_kit::test]
fn words_of_the_person_are_kept_when_an_example_is_added(cx: &mut TestAppContext) {
    let mac = ready_mac();
    let folder = tempfile::tempdir().unwrap();
    let (shell, _, cx) = arrive(&mac, cx);
    choose(folder.path(), cx);
    until(cx, "examples for an empty folder", |cx| {
        cx.update(|window, _| {
            window
                .try_find(ids::first_task(0))
                .and_then(|task| task.label().map(str::to_owned))
                .is_some_and(|label| label.contains("web page"))
        })
    });
    cx.update(|window, cx| {
        window.click(ids::COMPOSER, cx);
        window.input("In Kazakh.", cx);
    });
    frame(cx);
    click(cx, ids::first_task(0));
    let text = written(&shell, cx);
    assert!(text.starts_with("In Kazakh.\n"), "{text}");
}
