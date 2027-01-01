use std::fs;
use std::path::Path;
use std::sync::Arc;

use ade_core::{AgentStatus, BusEvent, SessionId};
use ade_services::News;
use ade_ui::command_palette::{Earlier, Sought, found, sections};
use ade_ui::{Shell, ids};
use gpui_kit::test::{TestQueryExt, TestWindowExt};
use gpui_kit::{Entity, TestAppContext, VisualTestContext};
use tempfile::TempDir;

use crate::script::script;
use crate::support::{
    cockpit, feed, frame, open, open_session, project, session, use_plain_shell, wait_until,
};

const MENU: &str = "popup-menu";

struct Desk {
    shell: Entity<Shell>,
    session: SessionId,
    room: TempDir,
}

fn many(count: usize) -> String {
    let hosts = (0..count).map(|number| format!("Host box-{number}\n  User deploy\n"));
    hosts.collect()
}

fn desk<'a>(cx: &'a mut TestAppContext, config: &str) -> (Desk, &'a mut VisualTestContext) {
    let room = TempDir::new().unwrap();
    fs::create_dir_all(room.path().join(".ssh")).unwrap();
    fs::write(room.path().join(".ssh/config"), config).unwrap();
    let (shell, cx) = open(cx, None);
    use_plain_shell(&shell, cx);
    let harbor = project("harbor_app");
    let mut running = session(&harbor, "Uneven splits", AgentStatus::Idle);
    running.project_root = room.path().to_path_buf();
    let events = vec![
        BusEvent::Project(Arc::new(harbor)),
        BusEvent::Session(Arc::new(running.clone())),
    ];
    feed(&shell, cx, events);
    open_session(&shell, cx, running.id);
    let home = room.path().to_path_buf();
    let cockpit = cockpit(&shell, cx);
    cockpit.update(cx, |cockpit, cx| cockpit.may_read_servers(home, cx));
    wait_until(cx, "the servers to be read", |cx| {
        frame(cx);
        let known = cockpit.read_with(cx, |cockpit, _| Arc::clone(cockpit.servers_known()));
        !known.servers.is_empty()
    });
    let desk = Desk {
        shell,
        session: running.id,
        room,
    };
    (desk, cx)
}

fn stands_in_for_the_shell(desk: &Desk, does: &str, cx: &mut VisualTestContext) {
    let shell = desk.room.path().join("bin/shell");
    script(&shell, does);
    let shell = shell.to_string_lossy().into_owned();
    cockpit(&desk.shell, cx).update(cx, |cockpit, cx| {
        let terminals = cockpit.terminals().clone();
        terminals.update(cx, |terminals, _| terminals.set_shell(shell));
    });
}

fn typed(desk: &Desk, words: &str, cx: &mut VisualTestContext) -> Vec<String> {
    cockpit(&desk.shell, cx).read_with(cx, |cockpit, cx| {
        let all = sections(cockpit, cx);
        let found = found(&all, (&[], Earlier::Last), &Sought::new(words));
        let rows = found.into_iter().flat_map(|section| section.rows);
        rows.map(|row| row.label.to_string()).collect()
    })
}

fn said(path: &Path) -> String {
    fs::read_to_string(path).unwrap_or_default()
}

#[gpui_kit::test]
fn a_server_is_found_by_its_name_and_opens_in_a_terminal(cx: &mut TestAppContext) {
    let config =
        "Host harbor-web\n  HostName web.example\n  User deploy\nHost harbor-*\n  Port 22\n";
    let (desk, cx) = desk(cx, config);
    let calls = desk.room.path().join("calls");
    let does = format!("echo \"$*\" >> \"{}\"; echo password:", calls.display());
    stands_in_for_the_shell(&desk, &does, cx);
    assert_eq!(typed(&desk, "harbor-w", cx), ["Terminal on harbor-web"]);
    assert_eq!(typed(&desk, "ssh", cx), ["Terminal on harbor-web"]);
    assert!(
        typed(&desk, "", cx)
            .iter()
            .all(|row| !row.contains("harbor-web"))
    );

    let cockpit = cockpit(&desk.shell, cx);
    cx.update(|window, cx| {
        cockpit.update(cx, |cockpit, cx| {
            cockpit.open_a_server("harbor-web", window, cx);
        });
    });
    frame(cx);
    wait_until(cx, "the connection to end", |cx| {
        frame(cx);
        cx.update(|window, _| window.try_find(ids::TERMINAL_ENDED).is_some())
    });
    assert_eq!(said(&calls), "-l -i -c ssh -- 'harbor-web'\n");
    let name = cockpit.read_with(cx, |cockpit, cx| {
        let terminals = cockpit.terminals().read(cx);
        terminals.active(desk.session).map(|tab| tab.name.clone())
    });
    assert_eq!(name.as_deref(), Some("harbor-web"));
    let closed =
        |window: &mut gpui_kit::Window| window.try_find_by_label("Connect again").is_some();
    assert!(cx.update(|window, _| closed(window)));
}

#[gpui_kit::test]
fn the_menu_shows_eight_servers_and_the_way_to_the_rest(cx: &mut TestAppContext) {
    let (desk, cx) = desk(cx, &many(12));
    let cockpit = cockpit(&desk.shell, cx);
    cockpit.update(cx, |cockpit, cx| {
        cockpit.show_panel(ade_ui::cockpit::PanelTab::Terminal, cx);
    });
    frame(cx);
    cx.update(|window, cx| window.click(ids::TERMINAL_OPEN_SHELL, cx));
    frame(cx);
    cx.update(|window, cx| window.click(ids::TERMINAL_NEW, cx));
    frame(cx);
    cx.update(|window, _| {
        assert!(window.try_find(MENU).is_some());
        let shows =
            |label: &str, window: &mut gpui_kit::Window| window.try_find_by_label(label).is_some();
        assert!(shows("box-7, deploy@box-7", window));
        assert!(!shows("box-8, deploy@box-8", window));
    });
    assert_eq!(typed(&desk, "ssh", cx).len(), 12);
}

#[gpui_kit::test]
fn the_services_and_the_connections_are_a_word_away(cx: &mut TestAppContext) {
    let (desk, cx) = desk(cx, "Host harbor-web\n");
    assert_eq!(
        typed(&desk, "mcp", cx),
        ["MCP calls of this conversation", "Connections"]
    );
    assert!(
        typed(&desk, "docker", cx).is_empty(),
        "there is no compose file"
    );
    let cockpit = cockpit(&desk.shell, cx);
    let news = News::Seen(Arc::default());
    cockpit.update(cx, |cockpit, cx| {
        let project = cockpit.selected_project().unwrap().id;
        cockpit.pretend_services(project, "/a/compose.yaml".into(), news, cx);
    });
    assert_eq!(typed(&desk, "docker", cx), ["Services"]);
    assert_eq!(typed(&desk, "Службы", cx), ["Services"]);
}

#[gpui_kit::test]
fn a_held_panel_opens_a_server_beside_its_own_session(cx: &mut TestAppContext) {
    let (desk, cx) = desk(cx, "Host harbor-web\n  User deploy\n");
    stands_in_for_the_shell(&desk, "sleep 60", cx);
    let lagoon = project("lagoon");
    let other = session(&lagoon, "Tide tables", AgentStatus::Idle);
    let id = other.id;
    let events = vec![
        BusEvent::Project(Arc::new(lagoon)),
        BusEvent::Session(Arc::new(other)),
    ];
    feed(&desk.shell, cx, events);
    let cockpit = cockpit(&desk.shell, cx);
    cockpit.update(cx, |cockpit, cx| {
        cockpit.panel_stands_apart(true, cx);
        cockpit.keep_the_panel_with(Some(desk.session), cx);
        cockpit.open_session(id, cx);
    });
    cx.update(|window, cx| {
        cockpit.update(cx, |cockpit, cx| {
            cockpit.open_a_server("harbor-web", window, cx);
        });
    });
    frame(cx);
    cockpit.read_with(cx, |cockpit, cx| {
        let terminals = cockpit.terminals().read(cx);
        let names = |session| terminals.tabs(session).iter().map(|tab| tab.name.clone());
        assert_eq!(names(desk.session).collect::<Vec<_>>(), ["harbor-web"]);
        assert_eq!(names(id).count(), 0);
        assert_eq!(cockpit.panel_stays_with(), Some(desk.session));
    });
}
