use std::path::Path;
use std::time::Duration;

use ade_core::{AgentKind, Surface};
use ade_devices::phones::{NoTool, Roll, Snag};
use ade_ui::cockpit::{Choices, RunState};
use ade_ui::ids;
use gpui_kit::test::TestWindowExt;
use gpui_kit::{TestAppContext, VisualTestContext};

use self::desk::{ANDROID, FLUTTER, IPHONE, NOT_SIGNED, RUNS, desk, roll, written_in};
use crate::support::agent::written;
use crate::support::settings::click;
use crate::support::{frame, wait_until};

mod desk;
mod iphone;

#[gpui_kit::test]
fn phones_stand_by_cable_each_with_its_state(cx: &mut TestAppContext) {
    let (desk, cx) = desk(FLUTTER, cx);
    let of = |cx: &mut VisualTestContext, id: &str| {
        cx.update(|window, _| {
            let row = window.try_find(ids::phone_row(id)).is_some();
            (row, window.try_find(ids::phone_choice(id)).is_some())
        })
    };
    cx.update(|window, _| {
        assert!(window.find(ids::PREVIEW_BY_CABLE).visible());
        assert!(window.find(ids::PREVIEW_DEVICE).visible());
    });
    for (id, can_be_chosen) in [
        (ANDROID, true),
        ("android:192.168.1.20:5555", true),
        ("android:0a388e93", false),
        ("android:ZX1G22", false),
    ] {
        assert_eq!(of(cx, id), (true, can_be_chosen), "{id}");
    }
    assert_eq!(of(cx, IPHONE), (false, false), "it stands with the iPhones");
    desk.shows(Surface::IosSim, cx);
    for (id, can_be_chosen) in [
        (IPHONE, true),
        ("ios:00008101-1", false),
        ("ios:00008130-2", false),
        ("ios:00008030-3", false),
    ] {
        assert_eq!(of(cx, id), (true, can_be_chosen), "{id}");
    }
    let nothing = Roll {
        phones: Vec::new(),
        lacks: vec![NoTool::Xcode15],
    };
    desk.cockpit
        .update(cx, |cockpit, cx| cockpit.use_phones(nothing, cx));
    frame(cx);
    cx.update(|window, _| assert!(window.find(ids::PREVIEW_BY_CABLE).visible()));
}

#[gpui_kit::test]
fn a_chosen_phone_shows_its_screen_and_is_let_go(cx: &mut TestAppContext) {
    let (desk, cx) = desk(FLUTTER, cx);
    assert!(desk.notes.starting("start").is_empty(), "nobody chose it");
    click(ids::phone_choice(ANDROID), cx);
    assert_eq!(desk.chosen(cx).as_deref(), Some(ANDROID));
    wait_until(cx, "the screen of the phone", |cx| {
        cx.update(|window, _| window.try_find(ids::PREVIEW_FRAME).is_some())
    });
    assert_eq!(
        desk.state(cx),
        RunState::Idle("./flutter run -d R58N12ABCDE".to_owned())
    );
    desk.chooses(None, cx);
    wait_until(cx, "the phone to be let go", |_| desk.notes.has("stop"));
    assert_eq!(desk.chosen(cx), None);
    assert_eq!(desk.state(cx), RunState::Idle(RUNS.to_owned()));
}

#[gpui_kit::test]
fn run_goes_to_the_chosen_phone_and_the_keys_of_flutter_work(cx: &mut TestAppContext) {
    let (desk, cx) = desk(FLUTTER, cx);
    desk.chooses(Some((ANDROID, "SM G973F")), cx);
    desk.runs(cx);
    wait_until(cx, "flutter to be asked", |cx| {
        desk.printed(cx).contains("asked run -d R58N12ABCDE")
    });
    assert!(desk.notes.has(&format!("start {ANDROID}")));
    wait_until(cx, "the button of a hot reload", |cx| {
        cx.update(|window, _| window.try_find(ids::PREVIEW_RELOAD).is_some())
    });
    cx.update(|window, _| {
        assert!(window.find(ids::PREVIEW_RUN).visible());
        assert!(window.find(ids::PREVIEW_DEVICE).visible());
    });
    click(ids::PREVIEW_RELOAD, cx);
    wait_until(cx, "a hot reload", |cx| {
        desk.printed(cx).contains("pressed r")
    });
    click(ids::PREVIEW_RESTART, cx);
    wait_until(cx, "a hot restart", |cx| {
        desk.printed(cx).contains("pressed R")
    });
    desk.cockpit
        .update(cx, |cockpit, cx| cockpit.stop_dev(desk.session, cx));
    frame(cx);
    cx.update(|window, _| assert!(window.try_find(ids::PREVIEW_RELOAD).is_none()));
}

fn saves(root: &Path, text: &str) {
    written_in(root, "lib/main.dart", text);
    let file = std::fs::File::options()
        .write(true)
        .open(root.join("lib/main.dart"))
        .unwrap();
    let now = file.metadata().unwrap().modified().unwrap();
    file.set_modified(now + Duration::from_secs(5)).unwrap();
}

#[gpui_kit::test]
fn a_command_that_has_nothing_to_do_with_the_phone_runs_without_it(cx: &mut TestAppContext) {
    let (desk, cx) = desk(FLUTTER, cx);
    desk.chooses(Some((IPHONE, "Test phone")), cx);
    let mut later = roll();
    later.phones[4].snag = Some(Snag::Away);
    desk.cockpit
        .update(cx, |cockpit, cx| cockpit.use_phones(later, cx));
    desk.is_run_by("echo served", cx);
    desk.runs(cx);
    wait_until(cx, "the web server", |cx| {
        desk.printed(cx).contains("served")
    });
    cx.update(|window, _| assert!(window.try_find(ids::PREVIEW_DEVICE_NOTE).is_none()));
}

#[gpui_kit::test]
fn a_saved_file_reloads_the_app_in_every_session(cx: &mut TestAppContext) {
    let (desk, cx) = desk(FLUTTER, cx);
    let root = desk.folder.path();
    written_in(root, "lib/main.dart", "void main() {}");
    let project = desk.project(cx);
    let other = cx.update(|window, cx| {
        desk.cockpit.update(cx, |cockpit, cx| {
            cockpit.turn_reloads_on_save(desk.session, cx);
            let choices = Choices::default().of(AgentKind::Shell);
            cockpit.start_session(project, choices, window, cx).unwrap()
        })
    });
    let both = [desk.session, other];
    for session in both {
        cx.update(|window, cx| {
            desk.cockpit
                .update(cx, |cockpit, cx| cockpit.run_dev(session, window, cx))
        });
        wait_until(cx, "flutter", |cx| {
            desk.printed_in(session, cx).contains("still here")
        });
    }
    for _ in 0..5 {
        cx.executor().advance_clock(Duration::from_secs(2));
        frame(cx);
        std::thread::sleep(Duration::from_millis(50));
    }
    saves(root, "void main() { two(); }");
    for session in both {
        wait_until(cx, "a hot reload", |cx| {
            cx.executor().advance_clock(Duration::from_secs(2));
            frame(cx);
            desk.printed_in(session, cx).contains("pressed r")
        });
    }
}

#[gpui_kit::test]
fn a_saved_file_reloads_the_app_only_where_it_was_wanted(cx: &mut TestAppContext) {
    let (desk, cx) = desk(FLUTTER, cx);
    let root = desk.folder.path();
    written_in(root, "lib/main.dart", "void main() {}");
    desk.runs(cx);
    wait_until(cx, "flutter", |cx| desk.printed(cx).contains("still here"));
    let later = |cx: &mut VisualTestContext| {
        cx.executor().advance_clock(Duration::from_secs(2));
        frame(cx);
    };
    saves(root, "void main() { one(); }");
    for _ in 0..5 {
        later(cx);
    }
    assert!(!desk.printed(cx).contains("pressed"), "it is off by itself");

    desk.cockpit.update(cx, |cockpit, cx| {
        cockpit.turn_reloads_on_save(desk.session, cx);
        assert!(cockpit.reloads_on_save(desk.session, cx));
    });
    for _ in 0..5 {
        later(cx);
        std::thread::sleep(Duration::from_millis(50));
    }
    std::thread::sleep(Duration::from_millis(50));
    saves(root, "void main() { two(); }");
    wait_until(cx, "a hot reload", |cx| {
        later(cx);
        desk.printed(cx).contains("pressed r")
    });
}

#[gpui_kit::test]
fn a_phone_that_is_locked_out_is_told_before_anything_runs(cx: &mut TestAppContext) {
    let (desk, cx) = desk(FLUTTER, cx);
    desk.chooses(Some((IPHONE, "Test phone")), cx);
    let mut later = roll();
    later.phones[4].snag = Some(Snag::Away);
    desk.cockpit
        .update(cx, |cockpit, cx| cockpit.use_phones(later, cx));
    desk.runs(cx);
    cx.update(|window, _| assert!(window.find(ids::PREVIEW_DEVICE_NOTE).visible()));
    assert!(desk.printed(cx).is_empty(), "nothing ran");
}

#[gpui_kit::test]
fn a_build_without_a_team_says_what_to_do_in_xcode(cx: &mut TestAppContext) {
    let (desk, cx) = desk(NOT_SIGNED, cx);
    desk.shows(Surface::IosSim, cx);
    desk.chooses(Some((IPHONE, "Test phone")), cx);
    desk.runs(cx);
    let told = |cx: &mut VisualTestContext| {
        desk.cockpit.read_with(cx, |cockpit, cx| {
            let fault = cockpit.fault_of_the_app_in(desk.session, cx)?;
            Some((fault.headline(), fault.answer().map(str::to_owned)))
        })
    };
    wait_until(cx, "the end to be told", |cx| told(cx).is_some());
    let (headline, answer) = told(cx).unwrap();
    assert_eq!(headline, "Xcode has no team to sign with");
    assert_eq!(answer.as_deref(), Some("Open Xcode"));
    frame(cx);
    cx.update(|window, _| assert!(window.find(ids::fault_main(ids::SERVER)).visible()));
}

#[gpui_kit::test]
fn the_log_of_the_app_is_narrowed_and_given_to_the_agent(cx: &mut TestAppContext) {
    let (desk, cx) = desk(FLUTTER, cx);
    desk.shows(Surface::IosSim, cx);
    desk.chooses(Some((IPHONE, "Test phone")), cx);
    cx.update(|window, _| assert!(window.try_find(ids::PHONE_LOG).is_none(), "nothing ran"));
    desk.runs(cx);
    let log = desk
        .shell
        .read_with(cx, |shell, cx| shell.panel().read(cx).phone_log().clone());
    wait_until(cx, "the log", |cx| {
        cx.update(|window, _| window.try_find(ids::PHONE_LOG).is_some())
    });
    click(ids::PHONE_LOG, cx);
    let texts = |cx: &mut VisualTestContext| -> Vec<(String, bool)> {
        log.read_with(cx, |log, _| {
            let lines = log.lines().iter();
            lines
                .map(|line| (line.text.to_string(), line.is_a_crash))
                .collect()
        })
    };
    wait_until(cx, "its lines", |cx| {
        cx.executor().advance_clock(Duration::from_secs(1));
        texts(cx)
            .iter()
            .any(|(text, _)| text.contains("still here"))
    });
    let crash: Vec<String> = texts(cx)
        .into_iter()
        .filter_map(|(text, is_a_crash)| is_a_crash.then_some(text))
        .collect();
    assert_eq!(crash.len(), 2, "{crash:?}");
    assert!(crash[0].contains("Unhandled Exception") && crash[1].contains("Cart.pay"));
    log.update(cx, |log, cx| {
        log.show_from(ade_devices::logbook::Level::Error, cx);
    });
    frame(cx);
    assert_eq!(texts(cx).len(), 2);
    let first = log.read_with(cx, |log, _| log.lines()[0].number);
    log.update(cx, |log, cx| {
        log.choose(first, false, cx);
        log.give(cx);
    });
    let given = |cx: &mut VisualTestContext| {
        desk.shell.read_with(cx, |shell, cx| {
            let session = shell.session().read(cx);
            session.attached(desk.session).first().cloned()
        })
    };
    wait_until(cx, "the draft", |cx| given(cx).is_some());
    assert!(written(&desk.shell, cx).contains("from its log"));
    let text = std::fs::read_to_string(given(cx).unwrap()).unwrap();
    assert!(text.contains("Unhandled Exception"), "{text}");
    assert!(
        !text.contains("Cart.pay") && !text.contains("cart opened"),
        "{text}"
    );
}

#[gpui_kit::test]
fn an_agent_runs_the_project_on_the_phone_only_after_the_person_saw_the_line(
    cx: &mut TestAppContext,
) {
    let (desk, cx) = desk(FLUTTER, cx);
    let refused = desk.agent_asks("device_run", cx);
    assert!(refused.contains("has not chosen a phone"), "{refused}");
    desk.chooses(Some((IPHONE, "Test phone")), cx);
    let unasked = desk.agent_asks("device_run", cx);
    assert!(unasked.contains("was not asked about this"), "{unasked}");
    assert!(matches!(desk.state(cx), RunState::Idle(_)));

    let shown = desk.agent_shows("device_run", cx);
    let line = "./flutter run -d 00008120-000A1C2E3F40001E";
    assert!(shown.contains(line), "{shown}");
    let too_early = desk.agent_asks("device_run", cx);
    assert!(too_early.contains("was not asked"), "{too_early}");
    desk.person_agrees("device_run", &shown, cx);
    assert!(desk.agent_asks("device_run", cx).contains("has begun"));
    wait_until(cx, "flutter to be asked", |cx| {
        desk.printed(cx).contains("still here")
    });
    let log = desk.agent_asks("device_logs", cx);
    assert!(log.contains("no cart"), "{log}");
    assert!(log.contains("cart opened"), "{log}");
    let again = desk.agent_shows("device_run", cx);
    assert!(again.contains("runs already"), "{again}");
}
