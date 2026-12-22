#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::sync::Arc;
use std::time::Duration;

use ade_core::{
    AgentKind, BusEvent, EventBus, PermissionMode, Project, Stage, Surface, TraceEvent, TraceKind,
    TracePayload,
};
use ade_mcp::{Listed, Toolbox};
use ade_ui::cockpit::PanelTab;
use ade_ui::ids;
use ade_ui::terminals::ToolServer;
use ade_ui::toasts;
use gpui_kit::test::TestWindowExt;
use gpui_kit::{Modifiers, TestAppContext, VisualTestContext};
use serde_json::json;

use support::device::{Notes, OnePage, TwoPhones, picture};
use support::{
    agent_screen, cockpit, feed, frame, open, open_on, open_session, use_fake_agent, wait_until,
    world,
};

fn call(toolbox: &Toolbox, session: ade_core::SessionId, tool: &str, arguments: serde_json::Value) {
    let runtime = tokio::runtime::Builder::new_current_thread()
        .build()
        .unwrap();
    let reply = runtime.block_on(toolbox.call(session, tool, arguments));
    assert!(!reply.failed, "{}", reply.text);
}

#[gpui_kit::test]
fn the_preview_shows_the_screen_of_the_device_the_agent_started(cx: &mut TestAppContext) {
    let home = tempfile::tempdir().unwrap();
    let bus = EventBus::new(256);
    let (shell, cx) = open_on(cx, &bus);
    cx.executor().allow_parking();
    let (_, running, _, events) = world();
    feed(&shell, cx, events);
    open_session(&shell, cx, running.id);
    let notes = Notes::default();
    let machine = Arc::new(OnePage {
        notes: notes.clone(),
    });
    let toolbox = Toolbox::on(bus.clone(), home.path(), machine);
    let cockpit = cockpit(&shell, cx);
    let panel = shell.read_with(cx, |shell, _| shell.panel().clone());
    cockpit.update(cx, |cockpit, cx| {
        cockpit.use_tools(toolbox.clone(), None, cx);
        cockpit.show_panel(PanelTab::Preview, cx);
    });
    frame(cx);
    assert_eq!(
        cockpit.read_with(cx, |cockpit, _| cockpit.surfaces_of(&running)),
        [Surface::IosSim, Surface::Android]
    );

    let target = json!({ "target": "http://localhost:5173" });
    call(&toolbox, running.id, "open_app", target);
    wait_until(cx, "the device to be known", |cx| {
        cockpit.read_with(cx, |cockpit, _| cockpit.device_surface(running.id)) == Some(Surface::Web)
    });
    assert_eq!(
        cockpit.read_with(cx, |cockpit, _| cockpit.surfaces_of(&running)),
        [Surface::IosSim, Surface::Android, Surface::Web]
    );
    std::thread::sleep(Duration::from_millis(400));
    frame(cx);
    assert_eq!(notes.frames(), 0);
    cx.update(|window, _| assert!(window.try_find(ids::PREVIEW_FRAME).is_none()));

    cockpit.update(cx, |cockpit, cx| cockpit.show_surface(Surface::Web, cx));
    wait_until(cx, "the live frame", |cx| {
        panel.read_with(cx, |panel, _| panel.has_frame(running.id))
    });
    cx.update(|window, _| assert!(window.find(ids::PREVIEW_FRAME).visible()));

    cockpit.update(cx, |cockpit, cx| cockpit.show_panel(PanelTab::Changes, cx));
    wait_until(cx, "the stream to rest", |_| notes.has("rest"));
    let streamed = notes.frames();
    std::thread::sleep(Duration::from_millis(400));
    assert_eq!(notes.frames(), streamed);
    assert!(!panel.read_with(cx, |panel, _| panel.has_frame(running.id)));

    cockpit.update(cx, |cockpit, cx| cockpit.show_panel(PanelTab::Preview, cx));
    wait_until(cx, "the frame to come back", |cx| {
        panel.read_with(cx, |panel, _| panel.has_frame(running.id))
    });
    call(&toolbox, running.id, "device_stop", json!({}));
    wait_until(cx, "the screen to go", |cx| {
        !panel.read_with(cx, |panel, _| panel.has_frame(running.id))
    });
    assert_eq!(
        cockpit.read_with(cx, |cockpit, _| cockpit.device_surface(running.id)),
        None
    );
    assert!(notes.has("stop"));
}

#[gpui_kit::test]
fn the_screen_comes_back_when_the_agent_starts_a_device_again(cx: &mut TestAppContext) {
    let home = tempfile::tempdir().unwrap();
    let bus = EventBus::new(256);
    let (shell, cx) = open_on(cx, &bus);
    cx.executor().allow_parking();
    let (_, running, _, events) = world();
    feed(&shell, cx, events);
    open_session(&shell, cx, running.id);
    let notes = Notes::default();
    let machine = Arc::new(OnePage {
        notes: notes.clone(),
    });
    let toolbox = Toolbox::on(bus.clone(), home.path(), machine);
    let cockpit = cockpit(&shell, cx);
    let panel = shell.read_with(cx, |shell, _| shell.panel().clone());
    cockpit.update(cx, |cockpit, cx| {
        cockpit.use_tools(toolbox.clone(), None, cx);
        cockpit.show_panel(PanelTab::Preview, cx);
    });
    let target = json!({ "target": "http://localhost:5173" });
    call(&toolbox, running.id, "open_app", target.clone());
    wait_until(cx, "the device to be known", |cx| {
        cockpit.read_with(cx, |cockpit, _| cockpit.device_surface(running.id)) == Some(Surface::Web)
    });
    cockpit.update(cx, |cockpit, cx| cockpit.show_surface(Surface::Web, cx));
    wait_until(cx, "the live frame", |cx| {
        panel.read_with(cx, |panel, _| panel.has_frame(running.id))
    });

    toolbox.close(running.id);
    wait_until(cx, "the first device to stop", |_| notes.has("stop"));
    let streamed = notes.frames();
    call(&toolbox, running.id, "open_app", target);

    wait_until(cx, "frames of the second device", |cx| {
        notes.frames() > streamed && panel.read_with(cx, |panel, _| panel.has_frame(running.id))
    });
    cx.update(|window, _| assert!(window.find(ids::PREVIEW_FRAME).visible()));
}

fn step(
    session: &ade_core::TaskSession,
    action: &str,
    detail: &str,
    capture: Option<String>,
) -> TraceEvent {
    TraceEvent::new(
        session.id,
        Stage::Direct,
        "usta",
        TraceKind::DeviceAction,
        action,
    )
    .with_payload(TracePayload::Device {
        platform: "web".to_owned(),
        action: action.to_owned(),
        detail: detail.to_owned(),
        capture,
    })
    .finished()
}

#[gpui_kit::test]
fn the_verification_card_shows_the_result_and_the_captures(cx: &mut TestAppContext) {
    let folder = tempfile::tempdir().unwrap();
    let capture = folder.path().join("1-01-failure_capture.png");
    std::fs::write(&capture, picture()).unwrap();
    let (shell, cx) = open(cx, None);
    let (_, running, _, events) = world();
    feed(&shell, cx, events);
    open_session(&shell, cx, running.id);
    let cockpit = cockpit(&shell, cx);
    cockpit.update(cx, |cockpit, cx| cockpit.show_panel(PanelTab::Preview, cx));
    frame(cx);
    cx.update(|window, _| assert!(window.try_find(ids::QA_CARD).is_none()));

    let shot = step(
        &running,
        "screenshot",
        "failure_capture",
        Some(capture.to_string_lossy().into_owned()),
    );
    let steps = vec![
        step(&running, "open_app", "http://localhost:5173", None),
        step(&running, "verify_begin", "checkout", None),
        step(&running, "check_passed", "the cart lists two items", None),
        step(&running, "check_failed", "total: shows 0.00", None),
        shot.clone(),
    ];
    let events = steps
        .into_iter()
        .map(|step| BusEvent::Trace(Arc::new(step)));
    feed(&shell, cx, events.collect());

    cx.update(|window, _| {
        assert!(window.find(ids::QA_CARD).visible());
        assert!(window.find(ids::QA_RESULT).visible());
        assert!(window.find(ids::qa_capture(shot.id)).visible());
    });
}

#[gpui_kit::test]
fn a_device_surface_says_what_is_missing_on_this_machine(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let (_, running, _, events) = world();
    feed(&shell, cx, events);
    open_session(&shell, cx, running.id);
    let cockpit = cockpit(&shell, cx);
    cockpit.update(cx, |cockpit, cx| {
        cockpit.show_panel(PanelTab::Preview, cx);
        cockpit.show_surface(Surface::IosSim, cx);
    });
    frame(cx);
    cx.update(|window, _| assert!(window.try_find(ids::PREVIEW_MISSING).is_none()));

    let hint = "axe is not installed. Install it with: brew install cameroncooke/axe/axe";
    cockpit.update(cx, |cockpit, cx| {
        cockpit.use_devices(
            vec![
                Listed::missing("ios", hint),
                Listed::ready("android:Pixel_9", "an emulator"),
            ],
            cx,
        );
    });
    frame(cx);

    cx.update(|window, _| assert!(window.find(ids::PREVIEW_MISSING).visible()));
    assert_eq!(
        cockpit.read_with(cx, |cockpit, _| cockpit
            .missing_device(Surface::IosSim)
            .map(str::to_owned)),
        Some(hint.to_owned())
    );
    cockpit.update(cx, |cockpit, cx| cockpit.show_surface(Surface::Android, cx));
    frame(cx);
    cx.update(|window, _| assert!(window.try_find(ids::PREVIEW_MISSING).is_none()));
}

#[gpui_kit::test]
fn the_agent_is_given_the_tools_and_its_device_stops_when_it_leaves(cx: &mut TestAppContext) {
    let folder = tempfile::tempdir().unwrap();
    let bus = EventBus::new(256);
    let (shell, cx) = open_on(cx, &bus);
    let agent = use_fake_agent(&shell, folder.path(), cx);
    let notes = Notes::default();
    let machine = Arc::new(OnePage {
        notes: notes.clone(),
    });
    let toolbox = Toolbox::on(bus.clone(), folder.path(), machine);
    let server = ToolServer {
        program: "/opt/usta/ade-ui".into(),
        home: folder.path().to_path_buf(),
    };
    let cockpit = cockpit(&shell, cx);
    let started = cx.update(|window, cx| {
        cockpit.update(cx, |cockpit, cx| {
            cockpit.use_tools(toolbox.clone(), Some(server), cx);
            let project = cockpit.register_project(Project::new("harbor_app", folder.path()), cx);
            cockpit.start_session(
                project,
                AgentKind::Claude,
                PermissionMode::Default,
                window,
                cx,
            )
        })
    });
    let id = started.expect("the project exists, so the session starts");
    wait_until(cx, "the agent to start", |cx| {
        agent_screen(&shell, id, cx).contains("ready")
    });

    let arguments = agent.arguments();
    assert!(
        arguments.contains("--mcp-config '{\"mcpServers\":{\"usta\":"),
        "{arguments}"
    );
    assert!(
        arguments.contains(&format!("\"--session\",\"{id}\"")),
        "{arguments}"
    );
    assert!(
        arguments.contains("\"command\":\"/opt/usta/ade-ui\""),
        "{arguments}"
    );

    call(&toolbox, id, "device_start", json!({}));
    assert!(notes.has("start") && !notes.has("stop"));
    cockpit.update(cx, |cockpit, cx| {
        let terminals = cockpit.terminals().clone();
        terminals.update(cx, |terminals, cx| {
            let tab = terminals.agent(id).map(|tab| tab.id).unwrap();
            terminals.close(id, tab, cx);
        });
    });
    wait_until(cx, "the device to stop", |_| notes.has("stop"));
}

#[gpui_kit::test]
fn a_phone_screen_fits_into_the_preview_above_the_verification_card(cx: &mut TestAppContext) {
    let home = tempfile::tempdir().unwrap();
    let bus = EventBus::new(256);
    let (shell, cx) = open_on(cx, &bus);
    cx.executor().allow_parking();
    let (_, running, _, events) = world();
    feed(&shell, cx, events);
    open_session(&shell, cx, running.id);
    let notes = Notes::default();
    notes.show_a_phone_screen();
    let machine = Arc::new(OnePage {
        notes: notes.clone(),
    });
    let toolbox = Toolbox::on(bus.clone(), home.path(), machine);
    let cockpit = cockpit(&shell, cx);
    let panel = shell.read_with(cx, |shell, _| shell.panel().clone());
    cockpit.update(cx, |cockpit, cx| {
        cockpit.use_tools(toolbox.clone(), None, cx);
        cockpit.show_panel(PanelTab::Preview, cx);
    });

    let target = json!({ "target": "http://localhost:5173" });
    call(&toolbox, running.id, "open_app", target);
    call(
        &toolbox,
        running.id,
        "verify_begin",
        json!({ "name": "sign in" }),
    );
    wait_until(cx, "the device to be known", |cx| {
        cockpit.read_with(cx, |cockpit, _| cockpit.device_surface(running.id)) == Some(Surface::Web)
    });
    cockpit.update(cx, |cockpit, cx| cockpit.show_surface(Surface::Web, cx));
    wait_until(cx, "the live frame", |cx| {
        panel.read_with(cx, |panel, _| panel.has_frame(running.id))
    });
    wait_until(cx, "the verification card", |cx| {
        cx.update(|window, _| window.try_find(ids::QA_CARD).is_some())
    });

    cx.update(|window, _| {
        let area = window.find(ids::PREVIEW_FRAME).bounds();
        let picture = window.find(ids::PREVIEW_PICTURE).bounds();
        let card = window.find(ids::QA_CARD).bounds();
        assert!(picture.size.height > gpui_kit::px(100.), "{picture:?}");
        assert!(
            picture.top() >= area.top() && picture.bottom() <= area.bottom(),
            "{picture:?} leaves {area:?}"
        );
        assert!(area.bottom() <= card.top(), "{area:?} covers {card:?}");
    });
}

#[gpui_kit::test]
fn each_phone_shows_on_its_own_tab_and_a_click_reaches_it(cx: &mut TestAppContext) {
    let home = tempfile::tempdir().unwrap();
    let bus = EventBus::new(256);
    let (shell, cx) = open_on(cx, &bus);
    cx.executor().allow_parking();
    let (_, running, _, events) = world();
    feed(&shell, cx, events);
    open_session(&shell, cx, running.id);
    let notes = Notes::default();
    notes.show_a_phone_screen();
    let machine = Arc::new(TwoPhones {
        notes: notes.clone(),
    });
    let toolbox = Toolbox::on(bus.clone(), home.path(), machine);
    let cockpit = cockpit(&shell, cx);
    cockpit.update(cx, |cockpit, cx| {
        cockpit.use_tools(toolbox.clone(), None, cx);
        cockpit.show_panel(PanelTab::Preview, cx);
    });
    for device in ["ios:sim-1", "android:emu-1"] {
        call(
            &toolbox,
            running.id,
            "device_start",
            json!({ "device": device }),
        );
    }
    wait_until(cx, "both devices to be known", |cx| {
        cockpit.read_with(cx, |cockpit, _| cockpit.device_surfaces(running.id).len()) == 2
    });

    for surface in [Surface::Android, Surface::IosSim] {
        cockpit.update(cx, |cockpit, cx| cockpit.show_surface(surface, cx));
        wait_until(cx, "the tab's phone", |cx| {
            frame(cx);
            cx.update(|window, _| window.try_find(ids::preview_screen(0)).is_some())
        });
        cx.update(|window, _| {
            assert!(window.try_find(ids::preview_screen(0)).is_some());
            assert!(
                window.try_find(ids::preview_screen(1)).is_none(),
                "{surface:?} shows another platform's phone"
            );
        });
    }

    cockpit.update(cx, |cockpit, cx| cockpit.show_surface(Surface::Android, cx));
    frame(cx);
    let shown = cx.update(|window, _| window.find(ids::preview_screen(0)).bounds());
    cx.simulate_click(shown.center(), Modifiers::default());
    wait_until(cx, "the click to reach the emulator", |_| {
        !notes.starting("tap").is_empty()
    });
    assert_eq!(notes.starting("tap"), ["tap android 450,2000"]);

    notes.stop_taking_taps();
    cx.simulate_click(shown.center(), Modifiers::default());
    wait_until(cx, "the lost touch to be said", |cx| {
        !touch_toasts(cx).is_empty()
    });
    assert!(touch_toasts(cx)[0].contains("the device is offline"));
    cx.update(|_, cx| {
        for id in 0..8 {
            toasts::dismiss(id, cx);
        }
    });
    cx.simulate_click(shown.center(), Modifiers::default());
    wait_until(cx, "the third click to reach the emulator", |_| {
        notes.starting("tap").len() == 3
    });
    for _ in 0..5 {
        frame(cx);
    }
    assert!(
        touch_toasts(cx).is_empty(),
        "the same failure is said twice"
    );
}

fn touch_toasts(cx: &mut VisualTestContext) -> Vec<String> {
    cx.update(|_, cx| {
        toasts::shown(cx)
            .iter()
            .map(|toast| toast.message().to_string())
            .filter(|message| message.contains("touch"))
            .collect()
    })
}
