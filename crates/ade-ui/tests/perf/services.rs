use std::path::PathBuf;
use std::sync::Arc;
use std::time::{Duration, Instant};

use ade_core::{AgentStatus, BusEvent, Program, Surface};
use ade_services::{Condition, Docker, News, Seen, Service};
use ade_ui::cockpit::PanelTab;
use ade_ui::ids;
use gpui_kit::TestAppContext;
use gpui_kit::test::TestWindowExt;
use tempfile::TempDir;

use crate::script::script;
use crate::support::{cockpit, feed, frame, open, open_session, project, session, wait_until};
use crate::{Frames, memory, within_budget};

const LOUD: &str = "line='GET /api/trips/4417/expenses 200 12ms request=a1b2c3 user=9'\n\
    while :; do n=0; while [ $n -lt 1000 ]; do echo \"$line $n\"; n=$((n + 1)); done; \
    sleep 0.1; done";
const LASTS: Duration = Duration::from_secs(60);
const SEEN: u64 = 100_000;

#[gpui_kit::test]
#[ignore = "a measurement: cargo test -p ade-ui --release --test perf -- --ignored --nocapture"]
fn a_loud_log_is_followed_within_the_frame_budget(cx: &mut TestAppContext) {
    let room = TempDir::new().unwrap();
    let tool = room.path().join("docker");
    script(&tool, LOUD);
    let (shell, cx) = open(cx, None);
    cx.executor().allow_parking();
    let harbor = project("harbor_app").with_surfaces([Surface::IosSim]);
    let running = session(&harbor, "Basket total", AgentStatus::Working);
    let events = vec![
        BusEvent::Project(Arc::new(harbor.clone())),
        BusEvent::Session(Arc::new(running.clone())),
    ];
    feed(&shell, cx, events);
    open_session(&shell, cx, running.id);
    let db = Service {
        name: "db".to_owned(),
        project: Some("harbor".to_owned()),
        copy: None,
        condition: Condition::Running,
        ports: Vec::new(),
        print: None,
        is_made: true,
        is_on_demand: false,
    };
    let news = News::Seen(Arc::new(Seen {
        services: vec![db],
        ..Seen::default()
    }));
    let cockpit = cockpit(&shell, cx);
    cockpit.update(cx, |cockpit, cx| {
        let finds = move || Some(Docker::at(Program::at(tool.clone())));
        cockpit.use_docker(Arc::new(finds), cx);
        cockpit.pretend_services(harbor.id, PathBuf::from("/a/compose.yaml"), news, cx);
        cockpit.show_panel(PanelTab::Preview, cx);
        cockpit.show_services(cx);
    });
    frame(cx);
    let mut quiet = Frames::new("services_without_a_log");
    for _ in 0..120 {
        quiet.frame(cx, |cx| cockpit.update(cx, |_, cx| cx.notify()));
    }
    quiet.report();
    memory("before_a_loud_log");

    cx.update(|window, cx| window.click(ids::service("db"), cx));
    let view = shell.read_with(cx, |shell, cx| shell.panel().read(cx).services().clone());
    let last = |cx: &mut gpui_kit::VisualTestContext| {
        let page = view.read_with(cx, |view, _| view.page());
        page.and_then(|page| page.lines.last().map(|line| line.number))
    };
    wait_until(cx, "the log to be full", |cx| {
        last(cx).is_some_and(|number| number > 5_000)
    });
    memory("with_a_full_log");
    let mut loud = Frames::new("services_with_ten_thousand_lines_a_second");
    let begun = Instant::now();
    while begun.elapsed() < LASTS {
        loud.frame(cx, |_| std::thread::sleep(Duration::ZERO));
        std::thread::sleep(Duration::from_millis(8));
    }
    let seen = last(cx).unwrap_or_default();
    memory("after_a_minute_of_a_loud_log");
    println!("PERF services_lines_followed={seen}");
    assert!(cfg!(debug_assertions) || seen > SEEN, "{seen}");
    within_budget(loud.report(), "a loud log");
}
