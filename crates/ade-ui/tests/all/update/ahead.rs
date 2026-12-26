use std::sync::atomic::Ordering;

use ade_core::Layout;
use ade_ui::prefs;
use gpui_kit::{px, size};

use super::*;

fn ready(version: &str) -> (String, String) {
    let is_ready = format!("Usta {version} is ready");
    let cell = format!("{is_ready} Restart");
    (is_ready, cell)
}

fn by_the_button() -> (String, String) {
    said("Usta 0.3, New version", "Update to 0.3")
}

fn itself(is_on: bool, cx: &mut VisualTestContext) {
    cx.update(|_, cx| prefs::change(cx, |prefs| prefs.updates_itself = is_on));
    passes(2, cx);
}

fn kept(cx: &mut VisualTestContext) -> Layout {
    cx.update(|_, cx| layout_memory::current(cx))
}

#[gpui_kit::test]
fn a_new_version_is_here_before_a_word_is_said_of_it(cx: &mut TestAppContext) {
    let (_shell, cx) = at_home(cx);
    let stand = Stand::begins(Way::Itself, cx);
    let mut told = Vec::new();
    while cx.executor().tick() {
        cx.update(|window, cx| window.render_frame(cx));
        told.push(cell_says(cx));
    }
    let offers = |told: &String| told.contains("Update") || told.contains("Downloading");
    assert!(!told.iter().any(offers), "{told:?}");
    assert_eq!(says(cx), ready("0.3"));
    assert_eq!(stand.offered(), ["v0.3.0-beta.41"]);
    assert_eq!((stand.begun(), stand.left()), (0, 0));

    looks_again(cx);
    assert_eq!(stand.offered().len(), 1, "once for a version");
    click(ids::BAR_VERSION, cx);
    assert!(!asks(cx), "nobody works");
    assert_eq!((stand.begun(), stand.left()), (1, 0));
}

#[gpui_kit::test]
fn a_restart_of_what_came_by_itself_asks_while_an_agent_works(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let desk = desk(&shell, cx);
    assert!(desk.start("usta/one", cx));
    let (session, _) = desk.started(None, cx);
    works(&shell, session, AgentStatus::Working, cx);
    let stand = Stand::by_itself(Way::Itself, cx);
    assert_eq!(says(cx), ready("0.3"));
    click(ids::BAR_VERSION, cx);
    assert!(asks(cx));
    assert_eq!(label(ids::QUESTION_ANSWER, cx), "When they finish");
    assert_eq!(label(ids::QUESTION_OTHER, cx), "Restart now");
    assert_eq!(stand.begun(), 0);
}

#[gpui_kit::test]
fn what_did_not_come_is_offered_by_the_button_without_a_reproach(cx: &mut TestAppContext) {
    let (_shell, cx) = at_home(cx);
    let stand = Stand::begins(Way::Itself, cx);
    stand.brings(Err(Fault::Stopped { at: 41 }));
    passes(2, cx);
    assert_eq!(says(cx), by_the_button());
    assert_eq!(stand.offered().len(), 1);

    stand.brings(Ok(Brought::Staged(staged("v0.3.0-beta.41"))));
    looks_again(cx);
    assert_eq!(stand.offered().len(), 2, "it goes on with the next look");
    assert_eq!(says(cx), ready("0.3"));
}

#[gpui_kit::test]
fn a_file_that_is_refused_is_not_loaded_twice(cx: &mut TestAppContext) {
    let (_shell, cx) = at_home(cx);
    let stand = Stand::begins(Way::Itself, cx);
    stand.brings(Err(Fault::WrongSignature));
    passes(2, cx);
    assert_eq!(says(cx), by_the_button());
    assert_eq!(stand.swept.load(Ordering::SeqCst), 1, "the image goes");
    looks_again(cx);
    looks_again(cx);
    assert_eq!(stand.offered().len(), 1);

    stand.answers(answer("v0.3.1-beta.42"));
    stand.brings(Ok(Brought::Staged(staged("v0.3.1-beta.42"))));
    looks_again(cx);
    assert_eq!(stand.offered(), ["v0.3.0-beta.41", "v0.3.1-beta.42"]);
    assert_eq!(says(cx), ready("0.3.1"));
}

#[gpui_kit::test]
fn a_newer_one_takes_the_place_of_one_that_is_ready(cx: &mut TestAppContext) {
    let (_shell, cx) = at_home(cx);
    let stand = Stand::by_itself(Way::Itself, cx);
    assert_eq!(says(cx), ready("0.3"));
    stand.answers(answer("v0.3.1-beta.42"));
    stand.brings(Ok(Brought::Staged(staged("v0.3.1-beta.42"))));
    looks_again(cx);
    assert_eq!(says(cx), ready("0.3.1"));
}

#[gpui_kit::test]
fn nothing_comes_by_itself_over_a_dear_network(cx: &mut TestAppContext) {
    let (_shell, cx) = at_home(cx);
    let stand = Stand::begins(Way::Itself, cx);
    stand.is_free.store(false, Ordering::SeqCst);
    passes(2, cx);
    assert_eq!(says(cx), by_the_button());
    assert!(stand.offered().is_empty(), "not a byte");
    click(ids::BAR_VERSION, cx);
    assert_eq!(says(cx), ready("0.3"), "who presses, knows");
}

#[gpui_kit::test]
fn a_copy_that_cannot_replace_itself_loads_nothing_by_itself(cx: &mut TestAppContext) {
    for way in [Way::Unsigned, Way::Elsewhere] {
        let (_shell, cx) = at_home(cx);
        let stand = Stand::by_itself(way, cx);
        assert_eq!(says(cx), said("Usta 0.3, Install by hand", "Download 0.3"));
        assert!(stand.offered().is_empty(), "{way:?}");
    }
}

#[gpui_kit::test]
fn nobody_to_ask_leaves_what_is_known_to_the_button(cx: &mut TestAppContext) {
    let (_shell, cx) = at_home(cx);
    cx.update(|_, cx| {
        layout_memory::change(cx, |kept| {
            kept.release = Some("v0.3.0-beta.41".to_owned());
            kept.release_asked_at = Some(ade_core::time::now().timestamp());
        });
    });
    let stand = Stand::begins(Way::Itself, cx);
    stand.answers(Heard::Nobody);
    passes(2, cx);
    assert_eq!(says(cx), by_the_button());
    stand.answers(answer("v0.3.0-beta.41"));
    looks_again(cx);
    assert_eq!(says(cx), ready("0.3"));
}

#[gpui_kit::test]
fn the_switch_in_settings_gives_the_button_back(cx: &mut TestAppContext) {
    let (_shell, cx) = at_home(cx);
    cx.simulate_resize(size(px(1440.), px(2800.)));
    click(ids::BAR_SETTINGS, cx);
    assert!(shows(cx, ids::SETTINGS_UPDATES_ITSELF));
    click(ids::SETTINGS_UPDATES_ITSELF, cx);
    assert!(!cx.update(|_, cx| prefs::read(cx).updates_itself));
    let stand = Stand::by_itself(Way::Itself, cx);
    assert_eq!(says(cx), by_the_button());
    assert!(stand.offered().is_empty());

    itself(true, cx);
    assert_eq!(says(cx), ready("0.3"), "switched on, it begins at once");
    cx.update(|_, cx| prefs::change(cx, |prefs| prefs.look_for_releases = false));
    frame(cx);
    assert!(!shows(cx, ids::SETTINGS_UPDATES_ITSELF), "nothing to load");
}

fn puts_off(cx: &mut VisualTestContext) {
    cx.update(|window, cx| window.dispatch_action(Box::new(LookForUpdate), cx));
    cx.run_until_parked();
    assert!(asks(cx));
    click(ids::QUESTION_OTHER, cx);
}

#[gpui_kit::test]
fn later_hides_what_is_ready_until_the_next_version(cx: &mut TestAppContext) {
    let (shell, cx) = at_home(cx);
    bind(&shell, cx);
    let stand = Stand::by_itself(Way::Itself, cx);
    puts_off(cx);
    assert!(!offers(cx));
    click(ids::BAR_SETTINGS, cx);
    assert_eq!(label(ids::SETTINGS_RELEASE, cx), "Restart", "it waits here");
    stand.answers(answer("v0.3.1-beta.42"));
    stand.brings(Ok(Brought::Staged(staged("v0.3.1-beta.42"))));
    looks_again(cx);
    assert_eq!(says(cx), ready("0.3.1"));
}

fn starts_after_an_exchange(told: Option<&str>, cx: &mut VisualTestContext) {
    let room = tempfile::tempdir().unwrap();
    if let Some(told) = told {
        std::fs::write(room.path().join("came-back"), told).unwrap();
    }
    let (program, own) = (std::env::current_exe().unwrap(), room.path().to_owned());
    cx.update(|_, cx| release::begins(program, own, cx))
        .detach();
    passes(2, cx);
}

fn was_left(cx: &mut VisualTestContext) {
    cx.update(|_, cx| {
        layout_memory::change(cx, |kept| {
            kept.release_left = Some("0.3.0-beta.41".to_owned());
        });
    });
}

#[gpui_kit::test]
fn a_version_that_did_not_start_is_not_put_in_place_by_itself_again(cx: &mut TestAppContext) {
    let (_shell, cx) = at_home(cx);
    was_left(cx);
    let stand = Stand::by_itself(Way::Itself, cx);
    assert!(stand.offered().is_empty(), "first what came of the last");
    starts_after_an_exchange(Some(""), cx);
    let did_not = said("Usta 0.3, Did not start", "Did not start");
    assert_eq!(says(cx), did_not);
    looks_again(cx);
    assert!(stand.offered().is_empty());
    assert_eq!(says(cx), did_not);
    let kept = kept(cx);
    assert_eq!(kept.release_refused.as_deref(), Some("0.3.0-beta.41"));
    assert_eq!(kept.release_left, None);
}

#[gpui_kit::test]
fn a_version_that_found_no_moment_is_made_ready_again(cx: &mut TestAppContext) {
    let (_shell, cx) = at_home(cx);
    was_left(cx);
    let stand = Stand::by_itself(Way::Itself, cx);
    assert!(stand.offered().is_empty());
    starts_after_an_exchange(None, cx);
    assert_eq!(stand.offered(), ["v0.3.0-beta.41"]);
    assert_eq!(says(cx), ready("0.3"));
}
