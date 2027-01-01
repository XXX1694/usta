use std::sync::Arc;

use ade_core::{AgentKind, AgentStatus, BusEvent, ProjectId};
use ade_ui::cockpit::{CenterView, Cockpit};
use ade_ui::connections::Tools;
use ade_ui::{connections::Around, ids};
use ade_words::{Tongue, here};
use gpui_kit::test::TestWindowExt;
use gpui_kit::{Entity, Pixels, TestAppContext, VisualTestContext, px, size};

use crate::support::{cockpit, feed, frame, open, open_session, project, session, wait_until};

const WAITING: &str = "linear: https://mcp.linear.app/mcp (HTTP) - ! Needs authentication\n\
    docs: https://docs.example/mcp (HTTP) - ✔ Connected\n\
    usta: /usr/bin/usta mcp - ✔ Connected\n";
const WELL: &str = "linear: https://mcp.linear.app/mcp (HTTP) - ✔ Connected\n\
    docs: https://docs.example/mcp (HTTP) - ✔ Connected\n\
    assets: https://assets.example/mcp (HTTP) - ✘ Failed to connect\n\
    usta: /usr/bin/usta mcp - ✔ Connected\n";
const A_NAMESAKE_ALONE: &str = "usta: /usr/bin/usta mcp - ✔ Connected\n";

fn said(cx: &mut VisualTestContext) -> Option<String> {
    frame(cx);
    cx.update(|window, _| {
        let sign = window.try_find(ids::SESSION_MCP)?;
        sign.label().map(ToOwned::to_owned)
    })
}

fn checks(cockpit: &Entity<Cockpit>, project: ProjectId, told: &str, cx: &mut VisualTestContext) {
    cockpit.update(cx, |cockpit, cx| {
        let connections = cockpit.connections().clone();
        connections.update(cx, |connections, cx| connections.pretend(project, told, cx));
    });
}

#[gpui_kit::test]
fn the_sign_follows_the_last_check_of_its_project_and_opens_it(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    cx.simulate_resize(size(px(1440.), px(900.)));
    let (harbor, other) = (project("harbor_app"), project("other_app"));
    let here_now = session(&harbor, "Receipts", AgentStatus::Idle);
    let mut guest = session(&harbor, "Guest", AgentStatus::Idle);
    guest.agent = AgentKind::Codex;
    let events = vec![
        BusEvent::Project(Arc::new(harbor.clone())),
        BusEvent::Project(Arc::new(other.clone())),
        BusEvent::Session(Arc::new(here_now.clone())),
        BusEvent::Session(Arc::new(guest.clone())),
    ];
    feed(&shell, cx, events);
    open_session(&shell, cx, here_now.id);
    let cockpit = cockpit(&shell, cx);
    assert_eq!(said(cx), None, "nobody has checked");

    checks(&cockpit, other.id, WAITING, cx);
    assert_eq!(said(cx), None, "another project was checked");

    checks(&cockpit, harbor.id, WAITING, cx);
    assert_eq!(said(cx).as_deref(), Some("MCP: 1 needs a sign-in"));
    checks(&cockpit, harbor.id, WELL, cx);
    assert_eq!(said(cx).as_deref(), Some("MCP: 3 connected"));
    checks(&cockpit, harbor.id, A_NAMESAKE_ALONE, cx);
    let one = said(cx);
    assert_eq!(one.as_deref(), Some("MCP: 1 connected"), "it is of others");
    checks(&cockpit, harbor.id, "", cx);
    assert_eq!(said(cx), None, "no server, no sign");
    checks(&cockpit, harbor.id, WELL, cx);

    open_session(&shell, cx, guest.id);
    assert_eq!(said(cx), None, "Codex has servers of its own");
    open_session(&shell, cx, here_now.id);

    checks(&cockpit, other.id, WAITING, cx);
    assert_eq!(said(cx).as_deref(), Some("MCP: 3 connected"));
    cx.update(|window, cx| window.click(ids::SESSION_MCP, cx));
    frame(cx);
    cockpit.read_with(cx, |cockpit, cx| {
        assert_eq!(cockpit.view(), CenterView::Settings);
        let chosen = cockpit.connections().read(cx).chosen();
        assert_eq!(chosen, Some(harbor.id));
    });
}

#[gpui_kit::test]
fn a_check_that_failed_leaves_no_sign(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let harbor = project("harbor_app");
    let receipts = session(&harbor, "Receipts", AgentStatus::Idle);
    let events = vec![
        BusEvent::Project(Arc::new(harbor.clone())),
        BusEvent::Session(Arc::new(receipts.clone())),
    ];
    feed(&shell, cx, events);
    open_session(&shell, cx, receipts.id);
    let cockpit = cockpit(&shell, cx);
    checks(&cockpit, harbor.id, WELL, cx);
    assert!(said(cx).is_some());
    let connections = cockpit.read_with(cx, |cockpit, _| cockpit.connections().clone());
    connections.update(cx, |connections, cx| {
        connections.use_tools(Arc::new(|_: &Around| Tools::default()));
        let around = Around {
            claude: "claude".to_owned(),
            shell: "/bin/sh".into(),
            root: harbor.root.clone(),
        };
        connections.check(harbor.id, around, cx);
    });
    wait_until(cx, "the failed check", |cx| {
        connections.read_with(cx, |connections, _| {
            let checked = connections.checked(harbor.id);
            checked.is_some_and(|checked| checked.servers.is_err())
        })
    });
    assert_eq!(said(cx), None);
}

#[gpui_kit::test]
fn the_sign_speaks_the_language_of_the_window(cx: &mut TestAppContext) {
    for (tongue, wanted) in [
        (Tongue::Russian, "MCP: 1 ждёт входа"),
        (Tongue::Kazakh, "MCP: 1 серверге кіру керек"),
    ] {
        let _here = here(tongue);
        let (shell, cx) = open(cx, None);
        let harbor = project("harbor_app");
        let receipts = session(&harbor, "Receipts", AgentStatus::Idle);
        let events = vec![
            BusEvent::Project(Arc::new(harbor.clone())),
            BusEvent::Session(Arc::new(receipts.clone())),
        ];
        feed(&shell, cx, events);
        open_session(&shell, cx, receipts.id);
        let cockpit = cockpit(&shell, cx);
        checks(&cockpit, harbor.id, WAITING, cx);
        assert_eq!(said(cx).as_deref(), Some(wanted));
    }
}

struct Drawn {
    wide: Pixels,
    high: Pixels,
    tooltip: Option<String>,
}

fn drawn(cx: &mut VisualTestContext) -> Drawn {
    frame(cx);
    cx.update(|window, _| {
        let sign = window.find(ids::SESSION_MCP);
        let size = sign.bounds().size;
        Drawn {
            wide: size.width,
            high: size.height,
            tooltip: sign.description().map(ToOwned::to_owned),
        }
    })
}

#[gpui_kit::test]
fn in_a_narrow_head_the_sign_is_a_plug_whose_tooltip_says_the_state(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    cx.simulate_resize(size(px(1440.), px(900.)));
    let harbor = project("harbor_app");
    let receipts = session(&harbor, "Receipts", AgentStatus::Idle);
    let events = vec![
        BusEvent::Project(Arc::new(harbor.clone())),
        BusEvent::Session(Arc::new(receipts.clone())),
    ];
    feed(&shell, cx, events);
    open_session(&shell, cx, receipts.id);
    let cockpit = cockpit(&shell, cx);
    checks(&cockpit, harbor.id, WAITING, cx);
    let opens = "Open Connections of this project";
    let in_words = drawn(cx);
    assert!(in_words.wide > in_words.high * 3., "the words are written");
    assert_eq!(in_words.tooltip.as_deref(), Some(opens));

    cx.simulate_resize(size(px(880.), px(640.)));
    let alone = drawn(cx);
    assert!(alone.wide <= alone.high * 1.5, "a plug alone");
    assert!(alone.wide < in_words.wide);
    assert_eq!(said(cx).as_deref(), Some("MCP: 1 needs a sign-in"));
    let told = format!("MCP: 1 needs a sign-in · {opens}");
    assert_eq!(alone.tooltip.as_deref(), Some(told.as_str()));
}
