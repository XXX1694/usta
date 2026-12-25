use std::time::Duration;

use ade_core::Layout;
use ade_ui::cockpit::PanelTab;
use ade_ui::{ids, layout_memory};
use gpui_kit::base::test_support::snapshots;
use gpui_kit::test::TestWindowExt;
use gpui_kit::{Modifiers, TestAppContext, VisualTestContext, point, px, size};

use crate::support::agent::{write, written};
use crate::support::failing::{Stage, headline, offers, presses, shows};
use crate::support::mac::until;
use crate::support::newcomer::{ASKS_TWICE, Newcomer, fills, ground};
use crate::support::pointer::bounds;
use crate::support::{agent_screen, frame, later, wait_until};

const LONG_MESSAGE: &str = "one\ntwo\nthree\nfour\nfive\nsix\nseven\neight";
const A_MOMENT: Duration = Duration::from_millis(100);

#[gpui_kit::test]
fn the_examples_stand_still_while_a_question_comes_and_goes(cx: &mut TestAppContext) {
    for room in [(1440., 900.), (880., 640.)] {
        for panel in [true, false] {
            let mut newcomer = Newcomer::begins(cx, room, panel);
            assert!(!shows(ids::SESSION_NOTICE, newcomer.cx));
            let before = newcomer.examples();
            assert!(before.iter().all(Option::is_some), "{room:?} {panel}");
            newcomer.is_asked();
            let asked = newcomer.examples();
            assert_eq!(asked, before, "asked, {room:?} {panel}");

            presses(ids::SESSION_NOTICE_MAIN, newcomer.cx);
            let first = newcomer.examples()[0];
            assert_eq!(first, before[0], "the terminal is open, {room:?} {panel}");
            let open = newcomer.places();
            newcomer.answers_both();
            assert!(!shows(ids::SESSION_NOTICE, newcomer.cx));
            assert_eq!(newcomer.places(), open, "answered, {room:?} {panel}");
        }
    }
}

#[gpui_kit::test]
fn the_question_stands_on_the_edge_of_the_text(cx: &mut TestAppContext) {
    for room in [(1440., 900.), (1000., 700.), (880., 640.)] {
        let newcomer = Newcomer::begins(cx, room, false);
        let question = bounds(newcomer.cx, ids::SESSION_QUESTION).unwrap();
        let writing = bounds(newcomer.cx, ids::COMPOSER).unwrap();
        assert_eq!(question.left(), writing.left(), "{room:?}");
    }
}

#[gpui_kit::test]
fn the_examples_give_way_together_and_never_slide(cx: &mut TestAppContext) {
    let mut newcomer = Newcomer::begins(cx, (880., 640.), false);
    newcomer.is_asked();
    let before = newcomer.examples();
    write(newcomer.cx, LONG_MESSAGE, "");
    frame(newcomer.cx);
    assert_eq!(newcomer.examples(), [None; 3], "no room is left for them");
    let shell = newcomer.desk.shell.clone();
    let chat = shell.read_with(newcomer.cx, |shell, _| shell.session().clone());
    newcomer.cx.update(|window, cx| {
        let composer = chat.read(cx).composer().clone();
        composer.update(cx, |composer, cx| composer.set_value("", window, cx));
    });
    frame(newcomer.cx);
    frame(newcomer.cx);
    assert_eq!(newcomer.examples(), before);
}

#[gpui_kit::test]
fn while_claude_code_asks_send_is_a_word_and_the_way_to_the_terminal_is_solid(
    cx: &mut TestAppContext,
) {
    let mut newcomer = Newcomer::begins(cx, (1440., 900.), false);
    newcomer.is_asked();
    write(newcomer.cx, "fix the total", "");
    let main = ground(ids::SESSION_NOTICE_MAIN, newcomer.cx);
    assert_eq!(ground(ids::COMPOSER_SEND, newcomer.cx), None);

    presses(ids::SESSION_NOTICE_MAIN, newcomer.cx);
    assert_eq!(ground(ids::COMPOSER_SEND, newcomer.cx), None);
    newcomer.answers_both();
    let send = ground(ids::COMPOSER_SEND, newcomer.cx);
    assert!(send.is_some(), "Claude Code listens, so Send is the one");
    assert_eq!(main, send, "the solid ground of the one primary action");
}

#[gpui_kit::test]
fn each_question_of_the_first_start_has_its_own_words_at_once(cx: &mut TestAppContext) {
    let mut newcomer = Newcomer::begins(cx, (1440., 900.), false);
    newcomer.is_asked();
    assert_eq!(
        headline(newcomer.cx),
        "Claude Code has a few short questions"
    );
    assert_eq!(offers(newcomer.cx), "Answer in terminal");
    presses(ids::SESSION_NOTICE_MAIN, newcomer.cx);
    assert_eq!(headline(newcomer.cx), "Claude Code sets itself up");

    newcomer.stage.config(false);
    newcomer.answers();
    newcomer.cx.executor().advance_clock(A_MOMENT);
    frame(newcomer.cx);
    assert_eq!(headline(newcomer.cx), "Do you trust this folder?");
    wait_until(newcomer.cx, "the second question", |cx| {
        agent_screen(&newcomer.desk.shell, newcomer.id, cx).contains("Trust this folder?")
    });

    newcomer.stage.config(true);
    newcomer.answers();
    newcomer.cx.executor().advance_clock(A_MOMENT);
    frame(newcomer.cx);
    newcomer.cx.executor().advance_clock(A_MOMENT);
    frame(newcomer.cx);
    assert_eq!(headline(newcomer.cx), "", "nothing is asked any more");
}

#[gpui_kit::test]
fn an_answered_question_is_not_followed_by_a_riddle(cx: &mut TestAppContext) {
    let stage = Stage::new(
        "echo 'Trust this folder?'; hear\nwhile [ ! -f \"$stage/go\" ]; do sleep 0.05; done\nstart; rest\n",
    );
    let (desk, cx) = stage.opens(cx);
    let config = stage.config(false);
    desk.cockpit
        .update(cx, |cockpit, _| cockpit.read_greetings_from(Some(config)));
    let id = desk.begins(stage.folder.path(), cx);
    until(cx, "the question to be told", |cx| !headline(cx).is_empty());
    cx.executor().advance_clock(Duration::from_secs(30));
    presses(ids::SESSION_NOTICE_MAIN, cx);
    stage.config(true);
    cx.update(|window, cx| window.press("enter", cx));
    for _ in 0..4 {
        later(cx);
        frame(cx);
    }
    assert_eq!(headline(cx), "");
    assert!(shows(ids::SESSION_STARTING, cx), "it starts now");
    stage.mac.write("bin/go", "");
    desk.is_ready(id, cx);
}

#[gpui_kit::test]
fn the_terminal_leaves_with_the_first_message_and_not_before(cx: &mut TestAppContext) {
    for panel in [false, true] {
        let mut newcomer = Newcomer::begins(cx, (1440., 900.), panel);
        let before = newcomer.panel();
        assert_eq!(before.0, panel);
        newcomer.is_asked();
        presses(ids::SESSION_NOTICE_MAIN, newcomer.cx);
        let asked = newcomer.places();
        assert_eq!(newcomer.panel(), (true, PanelTab::Terminal));
        newcomer.answers_both();
        assert_eq!(newcomer.panel(), (true, PanelTab::Terminal));
        assert_eq!(newcomer.places(), asked, "nothing moves by itself");
        assert!(
            !newcomer.types_there(),
            "the keyboard is in the message box"
        );

        write(newcomer.cx, "fix the total", "");
        assert_eq!(written(&newcomer.desk.shell, newcomer.cx), "fix the total");
        assert_eq!(newcomer.panel(), (true, PanelTab::Terminal));
        write(newcomer.cx, "", "enter");
        assert_eq!(newcomer.panel(), before, "it leaves with the message");
    }
}

#[gpui_kit::test]
fn a_message_that_waited_takes_the_terminal_along(cx: &mut TestAppContext) {
    let mut newcomer = Newcomer::begins(cx, (1440., 900.), false);
    write(newcomer.cx, "fix the total", "enter");
    newcomer.is_asked();
    presses(ids::SESSION_NOTICE_MAIN, newcomer.cx);
    newcomer.answers_both();
    until(newcomer.cx, "the message to go", |cx| {
        !newcomer
            .desk
            .cockpit
            .read_with(cx, |cockpit, _| cockpit.panel_shown())
    });
}

#[gpui_kit::test]
fn the_way_to_the_terminal_rests_while_the_keyboard_is_there(cx: &mut TestAppContext) {
    let mut newcomer = Newcomer::begins(cx, (1440., 900.), false);
    newcomer.is_asked();
    let rests = |cx: &mut VisualTestContext| {
        cx.update(|window, _| window.find(ids::SESSION_NOTICE_MAIN).disabled() == Some(true))
    };
    assert!(!rests(newcomer.cx));
    presses(ids::SESSION_NOTICE_MAIN, newcomer.cx);
    assert!(newcomer.types_there() && rests(newcomer.cx));
    write(newcomer.cx, "fix the total", "");
    assert!(
        !rests(newcomer.cx),
        "it gives the keyboard back to the terminal"
    );
}

#[gpui_kit::test]
fn an_example_lights_up_only_after_the_pointer_moved(cx: &mut TestAppContext) {
    let place = Newcomer::begins(cx, (1440., 900.), false).places()[1].unwrap();
    cx.update(|cx| layout_memory::install(None, Layout::fresh(), cx));
    let stage = Stage::new(ASKS_TWICE);
    let (desk, cx) = stage.opens(cx);
    cx.simulate_resize(size(px(1440.), px(900.)));
    cx.simulate_mouse_move(place.center(), None, Modifiers::default());
    desk.begins(stage.folder.path(), cx);
    frame(cx);
    assert_eq!(bounds(cx, ids::first_task(1)), Some(place));
    let resting = fills(place, cx).len();
    let beside = place.center() + point(px(3.), px(0.));
    cx.simulate_mouse_move(beside, None, Modifiers::default());
    frame(cx);
    frame(cx);
    assert!(fills(place, cx).len() > resting, "it moved onto it");
}

#[gpui_kit::test]
fn a_terminal_the_person_opened_stays(cx: &mut TestAppContext) {
    let opened_before = |newcomer: &mut Newcomer<'_>| {
        newcomer.desk.cockpit.update(newcomer.cx, |cockpit, cx| {
            cockpit.show_panel(PanelTab::Terminal, cx);
        });
        frame(newcomer.cx);
    };
    let mut newcomer = Newcomer::begins(cx, (1440., 900.), false);
    opened_before(&mut newcomer);
    newcomer.is_asked();
    presses(ids::SESSION_NOTICE_MAIN, newcomer.cx);
    newcomer.answers_both();
    newcomer.desk.says("fix the total", newcomer.cx);
    wait_until(newcomer.cx, "the message to arrive", |_| {
        newcomer.stage.typed().contains(&"fix the total".to_owned())
    });
    frame(newcomer.cx);
    assert_eq!(newcomer.panel(), (true, PanelTab::Terminal));

    let mut newcomer = Newcomer::begins(cx, (1440., 900.), false);
    newcomer.is_asked();
    presses(ids::SESSION_NOTICE_MAIN, newcomer.cx);
    for tab in [PanelTab::Changes, PanelTab::Terminal] {
        newcomer
            .desk
            .cockpit
            .update(newcomer.cx, |cockpit, cx| cockpit.show_panel(tab, cx));
    }
    frame(newcomer.cx);
    newcomer.cx.update(|window, cx| {
        let cockpit = newcomer.desk.cockpit.clone();
        cockpit.update(cx, |cockpit, cx| cockpit.show_agent_terminal(window, cx));
    });
    newcomer.answers_both();
    newcomer.desk.says("fix the total", newcomer.cx);
    wait_until(newcomer.cx, "the message to arrive", |_| {
        newcomer.stage.typed().contains(&"fix the total".to_owned())
    });
    frame(newcomer.cx);
    assert_eq!(newcomer.panel(), (true, PanelTab::Terminal));
}

#[gpui_kit::test]
fn an_example_says_where_it_goes_and_leaves_the_caret_at_its_end(cx: &mut TestAppContext) {
    let mut newcomer = Newcomer::begins(cx, (1440., 900.), false);
    let label = newcomer.cx.update(|window, _| {
        let row = window.find(ids::first_task(2));
        row.label().unwrap_or_default().to_owned()
    });
    let task = label.strip_prefix("Add to message: ").expect(&label);
    for at in [0, 2] {
        newcomer
            .cx
            .update(|window, cx| window.click(ids::first_task(at), cx));
        later(newcomer.cx);
        frame(newcomer.cx);
    }
    newcomer.cx.update(|window, cx| window.input(" Now.", cx));
    frame(newcomer.cx);
    assert_eq!(
        written(&newcomer.desk.shell, newcomer.cx),
        format!("{task} Now.")
    );
    newcomer.is_asked();
}

fn hint_of_send(cx: &mut VisualTestContext) -> Option<String> {
    cx.update(|window, _| {
        let id = gpui_kit::ElementId::from(ids::COMPOSER_SEND);
        snapshots(window)
            .iter()
            .find(|found| found.path().last() == Some(&id))
            .and_then(|send| send.description().map(str::to_owned))
    })
}

#[gpui_kit::test]
fn send_has_a_hint_only_when_something_is_written_and_has_to_wait(cx: &mut TestAppContext) {
    let stage = Stage::new("start; hear; prompt; rest\n");
    let (desk, cx) = stage.opens(cx);
    let id = desk.begins(stage.folder.path(), cx);
    desk.is_ready(id, cx);
    frame(cx);
    assert_eq!(hint_of_send(cx), None, "an empty message has no hint");
    write(cx, "fix the total", "");
    assert_eq!(hint_of_send(cx), None, "it simply goes");
    write(cx, "", "enter");
    wait_until(cx, "the work", |cx| desk.session(id, cx).main_agent_works());
    write(cx, "then add tests", "");
    let hint = hint_of_send(cx).unwrap_or_default();
    assert_eq!(
        hint,
        "It goes when the agent finishes. ⌘Enter sends it at once"
    );
}
