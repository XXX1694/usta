use std::fs;
use std::sync::Arc;
use std::time::Duration;

use ade_core::{Program, Surface};
use ade_services::{Condition, Docker, Line, Page, Part, Service};
use ade_ui::cockpit::PanelTab;
use ade_ui::ids;
use gpui_kit::test::TestWindowExt;
use gpui_kit::{TestAppContext, VisualTestContext};
use tempfile::TempDir;

use crate::pretend::{Pretend, Says};
use crate::support::services::{desk, is_there, service, shown};
use crate::support::{frame, wait_until};

fn log_of_api() -> Page {
    let told = [
        ("listening on :8080", Part::Plain),
        ("ERROR relation splits does not exist", Part::Fault),
        ("  at query (db.js:4)", Part::Trace),
        ("exit 3", Part::Plain),
    ];
    let line = |(number, (text, part)): (u64, (&str, Part))| Line {
        number,
        text: text.into(),
        part,
    };
    Page {
        lines: (0..).zip(told).map(line).collect(),
        skipped: 12,
        is_over: true,
        ..Page::default()
    }
}

#[gpui_kit::test]
fn a_click_opens_the_log_and_errors_stand_alone(cx: &mut TestAppContext) {
    let (desk, cx) = desk(cx, &[Surface::IosSim], &[]);
    desk.cockpit.update(cx, |cockpit, _| {
        cockpit.pretend_a_log(desk.project, "api", log_of_api());
    });
    let unmade = Service {
        is_made: false,
        ..service("mail", Condition::Stopped)
    };
    let services = vec![service("api", Condition::Failed(3)), unmade];
    desk.pretends(shown(services), cx);
    cx.update(|window, cx| window.click(ids::service("mail"), cx));
    frame(cx);
    assert!(!is_there(ids::SERVICE_LOG, cx), "it was never made");

    cx.update(|window, cx| window.click(ids::service("api"), cx));
    frame(cx);
    assert!(is_there(ids::SERVICE_LOG, cx));
    assert!(is_there(ids::SERVICE_LOG_SKIPPED, cx));
    let texts = |cx: &mut VisualTestContext| -> Vec<String> {
        cx.update(|window, _| {
            let drawn = gpui_kit::base::test_support::texts(window);
            let is_shown = |text: &str| log_of_api().lines.iter().any(|line| &*line.text == text);
            let drawn = drawn.iter().map(|text| text.text().to_owned());
            drawn.filter(|text| is_shown(text)).collect()
        })
    };
    assert_eq!(texts(cx).len(), 4);
    let view = desk
        .shell
        .read_with(cx, |shell, cx| shell.panel().read(cx).services().clone());
    view.update(cx, |view, cx| view.show_only_faults(true, cx));
    frame(cx);
    let alone = [
        "ERROR relation splits does not exist",
        "  at query (db.js:4)",
    ];
    assert_eq!(texts(cx), alone);

    cx.update(|window, cx| window.click(ids::service("api"), cx));
    frame(cx);
    assert!(!is_there(ids::SERVICE_LOG, cx));
}

#[gpui_kit::test]
fn a_hidden_log_ends_its_program_and_comes_back_with_the_view(cx: &mut TestAppContext) {
    let room = TempDir::new().unwrap();
    let pretend = Pretend::within(room.path());
    let process = room.path().join("process");
    let says = format!(
        "echo $$ > '{}'; echo ready; exec sleep 600",
        process.display()
    );
    let tool = pretend
        .tool("docker")
        .on(&["compose"], Says::does(&says))
        .ready();
    let (desk, cx) = desk(cx, &[Surface::IosSim], &[]);
    cx.executor().allow_parking();
    desk.cockpit.update(cx, |cockpit, cx| {
        let finds = move || Some(Docker::at(Program::at(tool.clone())));
        cockpit.use_docker(Arc::new(finds), cx);
    });
    desk.pretends(shown(vec![service("db", Condition::Running)]), cx);
    cx.update(|window, cx| window.click(ids::service("db"), cx));
    let view = desk
        .shell
        .read_with(cx, |shell, cx| shell.panel().read(cx).services().clone());
    let has_a_line = |cx: &mut VisualTestContext| {
        view.read_with(cx, |view, _| {
            view.page().is_some_and(|page| !page.lines.is_empty())
        })
    };
    wait_until(cx, "the log to speak", has_a_line);
    let written = fs::read_to_string(&process).unwrap();
    let is_running = || {
        let words = ["-o", "stat=", "-p", written.trim()];
        let told = Program::at("/bin/ps").ask(&words, Duration::from_secs(20));
        let state = told.unwrap().text();
        !state.trim().is_empty() && !state.trim().starts_with('Z')
    };
    assert!(is_running());
    desk.cockpit
        .update(cx, |cockpit, cx| cockpit.show_panel(PanelTab::Changes, cx));
    frame(cx);
    wait_until(cx, "the program of the log to end", |_| !is_running());
    desk.cockpit
        .update(cx, |cockpit, cx| cockpit.show_panel(PanelTab::Preview, cx));
    frame(cx);
    wait_until(cx, "the log to come back", has_a_line);
}

#[gpui_kit::test]
fn the_log_of_a_service_that_comes_up_again_is_read_again(cx: &mut TestAppContext) {
    let room = TempDir::new().unwrap();
    let pretend = Pretend::within(room.path());
    let hangs = Says::does("echo ready; exec sleep 600");
    let tool = pretend.tool("docker").on(&["compose"], hangs).ready();
    let (desk, cx) = desk(cx, &[Surface::IosSim], &[]);
    cx.executor().allow_parking();
    desk.cockpit.update(cx, |cockpit, cx| {
        let finds = move || Some(Docker::at(Program::at(tool.clone())));
        cockpit.use_docker(Arc::new(finds), cx);
    });
    desk.pretends(shown(vec![service("db", Condition::Failed(1))]), cx);
    cx.update(|window, cx| window.click(ids::service("db"), cx));
    wait_until(cx, "the log to be read", |_| pretend.calls().len() == 1);
    let view = desk
        .shell
        .read_with(cx, |shell, cx| shell.panel().read(cx).services().clone());
    let hears = |condition: Condition, cx: &mut VisualTestContext| {
        let news = shown(vec![service("db", condition)]);
        view.update(cx, |view, cx| view.hears(news, cx));
        frame(cx);
    };
    hears(Condition::Starting, cx);
    wait_until(cx, "the log to be read again", |_| {
        pretend.calls().len() == 2
    });
    hears(Condition::Healthy, cx);
    std::thread::sleep(Duration::from_millis(300));
    frame(cx);
    assert_eq!(pretend.calls().len(), 2, "it came up once");
}
