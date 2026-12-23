#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::path::PathBuf;
use std::time::Duration;

use ade_core::{Layout, SessionId};
use ade_ui::cockpit::PanelTab;
use ade_ui::{ids, layout_memory};
use gpui_kit::base::test_support::snapshots;
use gpui_kit::test::TestWindowExt;
use gpui_kit::{Background, Pixels, TestAppContext, VisualTestContext, px, size};

use support::agent::{write, written};
use support::failing::{Desk, Stage, headline, offers, presses, shows};
use support::mac::until;
use support::pointer::bounds;
use support::{agent_screen, frame, later, open_session, wait_until};

const ASKS_TWICE: &str = "echo 'Choose a look'; hear; echo 'Trust this folder?'; hear
start; hear; prompt; answer \"Done.\"; rest\n";
const NEVER_SET_UP: &str = "{}";
const LONG_MESSAGE: &str = "one\ntwo\nthree\nfour\nfive\nsix\nseven\neight";
const A_MOMENT: Duration = Duration::from_millis(100);

struct Newcomer<'a> {
    stage: Stage,
    desk: Desk,
    id: SessionId,
    cx: &'a mut VisualTestContext,
}

impl<'a> Newcomer<'a> {
    fn begins(cx: &'a mut TestAppContext, room: (f32, f32), panel: bool) -> Self {
        cx.update(|cx| layout_memory::install(None, Layout::default(), cx));
        let stage = Stage::new(ASKS_TWICE);
        let (desk, cx) = stage.opens(cx);
        cx.simulate_resize(size(px(room.0), px(room.1)));
        let config: PathBuf = stage.settings(NEVER_SET_UP);
        desk.cockpit
            .update(cx, |cockpit, _| cockpit.read_greetings_from(Some(config)));
        let id = desk.begins(stage.folder.path(), cx);
        if !panel {
            desk.cockpit
                .update(cx, |cockpit, cx| cockpit.toggle_panel(cx));
            frame(cx);
        }
        wait_until(cx, "the first question", |cx| {
            agent_screen(&desk.shell, id, cx).contains("Choose a look")
        });
        frame(cx);
        Self {
            stage,
            desk,
            id,
            cx,
        }
    }

    fn is_asked(&mut self) {
        until(self.cx, "the first question to be told", |cx| {
            !headline(cx).is_empty()
        });
    }

    fn answers(&mut self) {
        self.cx.update(|window, cx| window.press("enter", cx));
    }

    fn examples(&mut self) -> Vec<Option<Pixels>> {
        (0..3)
            .map(|at| bounds(self.cx, ids::first_task(at)).map(|row| row.top()))
            .collect()
    }

    fn panel(&mut self) -> (bool, PanelTab) {
        self.desk.cockpit.read_with(self.cx, |cockpit, _| {
            (cockpit.panel_shown(), cockpit.panel_tab())
        })
    }

    fn answers_both(&mut self) {
        self.stage.config(false);
        self.answers();
        wait_until(self.cx, "the second question", |cx| {
            agent_screen(&self.desk.shell, self.id, cx).contains("Trust this folder?")
        });
        self.stage.config(true);
        self.answers();
        self.desk.is_ready(self.id, self.cx);
        frame(self.cx);
    }
}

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
            newcomer.answers_both();
            assert!(!shows(ids::SESSION_NOTICE, newcomer.cx));
            assert_eq!(newcomer.examples(), before, "answered, {room:?} {panel}");
        }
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

fn ground(id: &'static str, cx: &mut VisualTestContext) -> Option<Background> {
    cx.update(|window, _| {
        let scale = window.scale_factor();
        let place = window.find(id).bounds().scale(scale);
        let painted = window.painted_quads().into_iter();
        let mut under = painted.filter(|quad| {
            let apart = quad.bounds.origin - place.origin;
            let near = |side: gpui_kit::ScaledPixels| side.0.abs() < 1.5;
            near(apart.x) && near(apart.y) && near(quad.bounds.size.width - place.size.width)
        });
        under
            .find(|quad| !quad.background.is_transparent())
            .map(|quad| quad.background)
    })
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
        "Claude Code has two short questions first"
    );
    assert_eq!(offers(newcomer.cx), "Answer in terminal");
    presses(ids::SESSION_NOTICE_MAIN, newcomer.cx);
    assert_eq!(headline(newcomer.cx), "First, how should Claude Code look?");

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
fn the_terminal_leaves_when_its_questions_are_answered(cx: &mut TestAppContext) {
    for panel in [false, true] {
        let mut newcomer = Newcomer::begins(cx, (1440., 900.), panel);
        let before = newcomer.panel();
        assert_eq!(before.0, panel);
        newcomer.is_asked();
        presses(ids::SESSION_NOTICE_MAIN, newcomer.cx);
        assert_eq!(newcomer.panel(), (true, PanelTab::Terminal));
        newcomer.answers_both();
        assert_eq!(newcomer.panel(), before);
        let types_there = newcomer.cx.update(|window, cx| {
            let cockpit = newcomer.desk.cockpit.read(cx);
            cockpit.types_in_a_terminal(window, cx)
        });
        assert!(!types_there, "the keyboard is in the message box");
        write(newcomer.cx, "fix the total", "");
        assert_eq!(written(&newcomer.desk.shell, newcomer.cx), "fix the total");
    }
}

#[gpui_kit::test]
fn a_terminal_is_not_taken_away_under_another_session(cx: &mut TestAppContext) {
    let mut newcomer = Newcomer::begins(cx, (1440., 900.), false);
    newcomer.is_asked();
    presses(ids::SESSION_NOTICE_MAIN, newcomer.cx);
    newcomer.stage.config(true);
    newcomer.stage.plays("rest\n");
    let folder = newcomer.stage.folder.path().to_path_buf();
    newcomer.desk.begins(&folder, newcomer.cx);
    let first = newcomer.desk.cockpit.read_with(newcomer.cx, |cockpit, cx| {
        let terminals = cockpit.terminals().read(cx);
        terminals.running_agent(newcomer.id, cx).unwrap()
    });
    for _ in 0..2 {
        first.update(newcomer.cx, |first, cx| first.type_text("\r", cx));
    }
    newcomer.desk.is_ready(newcomer.id, newcomer.cx);
    frame(newcomer.cx);
    assert_eq!(newcomer.panel(), (true, PanelTab::Terminal));

    open_session(&newcomer.desk.shell, newcomer.cx, newcomer.id);
    frame(newcomer.cx);
    assert!(!newcomer.panel().0, "back at its own chat it leaves");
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
