use std::io::{Read as _, Write as _};
use std::net::{TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use ade_core::{AgentKind, Project, SessionId, Store, Surface};
use ade_project::{Config, Run};
use ade_ui::cockpit::{Choices, PanelTab, RunState, SlotStart};
use ade_ui::{Shell, ids};
use gpui_kit::test::TestWindowExt;
use gpui_kit::{Entity, TestAppContext, VisualTestContext};
use tempfile::TempDir;

use crate::own_ports::OwnPorts;
use crate::support::repo::Repo;
use crate::support::yard::Desk;
use crate::support::{cockpit, frame, open, use_plain_shell, wait_until};

const BLOCKS_OF_A_TEST: usize = 2;
const PLANNED: &str = "http://localhost:5173/shop";
const SERVES_ITS_FOLDER: &str = concat!(
    "exec perl -MIO::Socket::INET -e '",
    r#"$s = IO::Socket::INET->new(LocalAddr => "127.0.0.1", LocalPort => $ENV{PORT}, "#,
    r#"Listen => 5, ReuseAddr => 1) or die "listen EADDRINUSE: address already in use\n"; "#,
    r#"while ($c = $s->accept) { sysread $c, $_, 4096; "#,
    r#"print $c "HTTP/1.0 200 OK\r\n\r\n$ENV{PWD}"; close $c }'"#,
);

fn site(shell: &Entity<Shell>, run: Run, cx: &mut VisualTestContext) -> Desk {
    use_plain_shell(shell, cx);
    let repo = Repo::new();
    repo.write(".gitignore", "told.txt\n");
    let config = Config {
        run: run.clone(),
        ..Config::default()
    };
    config.save(&repo.root).unwrap();
    repo.commit_all("project");
    let home = TempDir::new().unwrap();
    let store = Arc::new(Store::open(&home.path().join("usta.db")).unwrap());
    let ports = OwnPorts::of(store.clone(), BLOCKS_OF_A_TEST);
    let cockpit = cockpit(shell, cx);
    let project = cockpit.update(cx, |cockpit, cx| {
        cockpit.use_home(home.path().to_path_buf(), cx);
        cockpit.use_store(store, cx);
        cockpit.use_ports(ports);
        cockpit.use_worktrees(Some(repo.base.join("worktrees")));
        let shop = Project::new("shop", &repo.root).with_surfaces([Surface::Web]);
        cockpit.register_project(shop, cx)
    });
    let is_read = |cx: &mut VisualTestContext, is_done: fn(&Run, Option<&Run>) -> bool| {
        cockpit.read_with(cx, |cockpit, _| {
            let setup = cockpit.setup(project);
            setup.is_some_and(|setup| is_done(&setup.config.run, setup.approved_run.as_ref()))
        })
    };
    wait_until(cx, "the project to be read", |cx| {
        is_read(cx, |run, _| run.dev.is_some())
    });
    cockpit.update(cx, |cockpit, cx| cockpit.approve_run(project, run, cx));
    wait_until(cx, "the commands to be approved", |cx| {
        is_read(cx, |_, approved| approved.is_some())
    });
    Desk {
        repo,
        home,
        cockpit,
        project,
    }
}

fn serving() -> Run {
    Run {
        dev: Some(SERVES_ITS_FOLDER.to_owned()),
        preview: Some(PLANNED.to_owned()),
        ..Run::default()
    }
}

fn starts(
    site: &Desk,
    branch: &str,
    after: Option<SessionId>,
    cx: &mut VisualTestContext,
) -> (SessionId, PathBuf) {
    assert!(site.start(branch, cx));
    site.started(after, cx)
}

fn runs(site: &Desk, session: SessionId, cx: &mut VisualTestContext) {
    let runs = cx.update(|window, cx| {
        site.cockpit.update(cx, |cockpit, cx| {
            cockpit.open_session(session, cx);
            cockpit.run_dev(session, window, cx)
        })
    });
    assert!(runs, "the approved command runs");
    frame(cx);
}

fn address(site: &Desk, session: SessionId, cx: &mut VisualTestContext) -> Option<String> {
    cx.executor().advance_clock(Duration::from_millis(500));
    site.cockpit
        .read_with(cx, |cockpit, _| cockpit.preview_address(session))
}

fn port_in(address: &str) -> u16 {
    let place = address.strip_prefix("http://localhost:").unwrap();
    place.split('/').next().unwrap().parse().unwrap()
}

fn page(address: &str) -> Option<String> {
    let mut door = TcpStream::connect(("127.0.0.1", port_in(address))).ok()?;
    door.set_read_timeout(Some(Duration::from_secs(5))).ok()?;
    door.write_all(b"GET / HTTP/1.0\r\n\r\n").ok()?;
    let mut answer = String::new();
    door.read_to_string(&mut answer).ok()?;
    Some(answer.split_once("\r\n\r\n")?.1.to_owned())
}

fn served(site: &Desk, session: SessionId, cx: &mut VisualTestContext) -> (String, PathBuf) {
    let mut found = None;
    wait_until(cx, "the page to be served", |cx| {
        let address = address(site, session, cx);
        found = address.and_then(|address| {
            let folder = PathBuf::from(page(&address)?);
            Some((address, folder.canonicalize().ok()?))
        });
        found.is_some()
    });
    found.unwrap()
}

fn headline(site: &Desk, session: SessionId, cx: &mut VisualTestContext) -> Option<String> {
    site.cockpit.read_with(cx, |cockpit, cx| {
        let fault = cockpit.fault_of_the_app_in(session, cx)?;
        Some(format!("{}. {}", fault.headline(), fault.advice()))
    })
}

#[gpui_kit::test]
fn two_worktrees_of_one_site_show_two_pages(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let site = site(&shell, serving(), cx);
    let (one, first) = starts(&site, "usta/one", None, cx);
    let (two, second) = starts(&site, "usta/two", Some(one), cx);
    runs(&site, one, cx);
    runs(&site, two, cx);
    let (at_one, from_one) = served(&site, one, cx);
    let (at_two, from_two) = served(&site, two, cx);
    assert_ne!(at_one, at_two);
    assert_eq!(from_one, first.canonicalize().unwrap());
    assert_eq!(from_two, second.canonicalize().unwrap());
    for address in [&at_one, &at_two] {
        assert!(address.ends_with("/shop"), "the page stays: {address}");
    }
}

#[gpui_kit::test]
fn a_port_somebody_else_has_is_left_to_him_and_the_window_says_so(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let site = site(&shell, serving(), cx);
    let (session, _) = starts(&site, "usta/one", None, cx);
    let lent = port_in(&address(&site, session, cx).unwrap());
    let stranger = TcpListener::bind(("127.0.0.1", lent)).unwrap();
    runs(&site, session, cx);
    wait_until(cx, "another port to be lent", |cx| {
        address(&site, session, cx).is_some_and(|address| port_in(&address) != lent)
    });
    served(&site, session, cx);
    let says_so = |cx: &mut VisualTestContext| {
        frame(cx);
        cx.update(|window, _| window.try_find(ids::PREVIEW_PORT).is_some())
    };
    assert!(says_so(cx));
    drop(stranger);

    runs(&site, session, cx);
    wait_until(cx, "the line to go with the next run", |cx| !says_so(cx));
    served(&site, session, cx);
}

#[gpui_kit::test]
fn a_worktree_that_runs_nothing_shows_no_page_of_a_neighbour(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let neighbour = TcpListener::bind("127.0.0.1:0").unwrap();
    let his = neighbour.local_addr().unwrap().port();
    let run = Run {
        dev: Some(format!(
            "echo 'Local: http://localhost:{his}/'; exec sleep 60"
        )),
        preview: Some(PLANNED.to_owned()),
        ..Run::default()
    };
    let site = site(&shell, run, cx);
    let (session, _) = starts(&site, "usta/one", None, cx);
    site.cockpit
        .update(cx, |cockpit, cx| cockpit.show_panel(PanelTab::Preview, cx));
    frame(cx);
    let own = address(&site, session, cx).unwrap();
    assert!((42_000..49_000).contains(&port_in(&own)), "{own}");
    let not_running = format!(
        "Not running. This worktree has a page of its own, on port {}.",
        port_in(&own)
    );
    assert_eq!(headline(&site, session, cx), Some(not_running.clone()));

    runs(&site, session, cx);
    wait_until(cx, "what the server says to be read", |cx| {
        address(&site, session, cx).is_some_and(|address| port_in(&address) == his)
    });
    site.cockpit
        .update(cx, |cockpit, cx| cockpit.stop_dev(session, cx));
    wait_until(cx, "the address of the ended server to go", |cx| {
        address(&site, session, cx).as_ref() == Some(&own)
    });
    assert_eq!(headline(&site, session, cx), Some(not_running));
}

fn told(folder: &Path, cx: &mut VisualTestContext) -> String {
    let file = folder.join("told.txt");
    let read = || std::fs::read_to_string(&file).unwrap_or_default();
    wait_until(cx, "the command to say what it knows", |_| {
        read().ends_with('\n')
    });
    read().trim().to_owned()
}

#[gpui_kit::test]
fn the_setup_of_a_worktree_knows_its_port_and_the_project_folder_has_none(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let tells = r#"echo "${USTA_PORT:-none} ${USTA_PORTS:-none}" > told.txt"#;
    let run = Run {
        setup: Some(tells.to_owned()),
        dev: Some(tells.to_owned()),
        preview: Some(PLANNED.to_owned()),
    };
    let site = site(&shell, run, cx);
    let wanted = SlotStart {
        project: site.project,
        choices: Choices::default().of(AgentKind::Shell),
        branch: "usta/one".to_owned(),
        from: None,
        setup: true,
        task: None,
    };
    cx.update(|window, cx| {
        site.cockpit
            .update(cx, |cockpit, cx| cockpit.start_in_slot(wanted, window, cx))
    });
    let (session, folder) = site.started(None, cx);
    let own = port_in(&address(&site, session, cx).unwrap());
    assert_eq!(told(&folder, cx), format!("{own} 10"));

    let at_home = cx.update(|window, cx| {
        site.cockpit.update(cx, |cockpit, cx| {
            let choices = Choices::default().of(AgentKind::Shell);
            cockpit
                .start_session(site.project, choices, window, cx)
                .unwrap()
        })
    });
    wait_until(cx, "the command to be ready", |cx| {
        site.cockpit.read_with(cx, |cockpit, cx| {
            matches!(cockpit.run_state(at_home, cx), RunState::Idle(_))
        })
    });
    runs(&site, at_home, cx);
    assert_eq!(told(&site.repo.root, cx), "none none");
    assert_eq!(address(&site, at_home, cx).as_deref(), Some(PLANNED));
}
