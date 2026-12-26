use std::sync::Arc;
use std::time::Duration;

use ade_core::{
    BusEvent, EventBus, PermissionMode, Project, Stage, Surface, TraceEvent, TraceKind,
    TracePayload,
};
use ade_mcp::{Listed, Toolbox};
use ade_ui::cockpit::{Choices, PanelTab};
use ade_ui::ids;
use ade_ui::terminals::ToolServer;
use gpui_kit::test::TestWindowExt;
use gpui_kit::{ImgResourceLoader, Resource, TestAppContext, px, size};
use serde_json::json;

use crate::support::device::{Notes, OnePage, picture};
use crate::support::{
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
        cockpit.show_panel(PanelTab::Changes, cx);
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
    let rests = |times: usize| notes.starting("rest").len() >= times;
    wait_until(cx, "the tools to look away", |_| rests(1));
    let looked = notes.frames();
    std::thread::sleep(Duration::from_millis(400));
    frame(cx);
    assert_eq!(notes.frames(), looked, "nobody watches, so nothing is shot");
    cx.update(|window, _| assert!(window.try_find(ids::PREVIEW_FRAME).is_none()));

    cockpit.update(cx, |cockpit, cx| cockpit.show_panel(PanelTab::Preview, cx));
    assert_eq!(
        cockpit.read_with(cx, |cockpit, _| cockpit.active_surface()),
        Some(Surface::Web),
        "the preview is where the agent is"
    );
    wait_until(cx, "the live frame", |cx| {
        panel.read_with(cx, |panel, cx| panel.has_frame(running.id, cx))
    });
    cx.update(|window, _| assert!(window.find(ids::PREVIEW_FRAME).visible()));

    cockpit.update(cx, |cockpit, cx| cockpit.show_panel(PanelTab::Changes, cx));
    wait_until(cx, "the stream to rest", |_| rests(2));
    let streamed = notes.frames();
    std::thread::sleep(Duration::from_millis(400));
    assert_eq!(notes.frames(), streamed);
    assert!(!panel.read_with(cx, |panel, cx| panel.has_frame(running.id, cx)));

    cockpit.update(cx, |cockpit, cx| cockpit.show_panel(PanelTab::Preview, cx));
    wait_until(cx, "the frame to come back", |cx| {
        panel.read_with(cx, |panel, cx| panel.has_frame(running.id, cx))
    });
    call(&toolbox, running.id, "device_stop", json!({}));
    wait_until(cx, "the screen to go", |cx| {
        !panel.read_with(cx, |panel, cx| panel.has_frame(running.id, cx))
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
        panel.read_with(cx, |panel, cx| panel.has_frame(running.id, cx))
    });

    toolbox.close(running.id);
    wait_until(cx, "the first device to stop", |_| notes.has("stop"));
    let streamed = notes.frames();
    call(&toolbox, running.id, "open_app", target);

    wait_until(cx, "frames of the second device", |cx| {
        notes.frames() > streamed
            && panel.read_with(cx, |panel, cx| panel.has_frame(running.id, cx))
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
fn a_low_window_keeps_its_height_for_the_screen_and_not_for_the_steps(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let (_, running, _, events) = world();
    feed(&shell, cx, events);
    open_session(&shell, cx, running.id);
    let cockpit = cockpit(&shell, cx);
    cockpit.update(cx, |cockpit, cx| cockpit.show_panel(PanelTab::Preview, cx));
    let checked = ["the cart", "the total", "the coupon", "the receipt"];
    let steps = checked.map(|what| step(&running, "check_passed", what, None));
    let ids = [0, 1, 2, 3].map(|at: usize| steps[at].id);
    let events = steps.map(|step| BusEvent::Trace(Arc::new(step)));
    feed(&shell, cx, events.to_vec());
    let sees = |cx: &mut gpui_kit::VisualTestContext| {
        frame(cx);
        cx.update(|window, _| ids.map(|id| window.try_find(ids::qa_step(id)).is_some()))
    };
    cx.simulate_resize(size(px(1440.), px(900.)));
    assert_eq!(sees(cx), [true; 4]);
    cx.simulate_resize(size(px(880.), px(640.)));
    assert_eq!(sees(cx), [false, true, true, true], "the last three");
    cx.update(|window, cx| window.click(ids::QA_MORE, cx));
    assert_eq!(sees(cx), [true; 4]);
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

    let picture = Resource::Path(Arc::from(capture.as_path()));
    cockpit.update(cx, |cockpit, cx| cockpit.show_panel(PanelTab::Changes, cx));
    frame(cx);
    cx.update(|_, cx| {
        let is_kept = cx.has_asset::<ImgResourceLoader>(&picture);
        assert!(!is_kept, "a picture nobody sees stays in memory");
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
                Choices::default().with_mode(PermissionMode::Default),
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
        panel.read_with(cx, |panel, cx| panel.has_frame(running.id, cx))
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
