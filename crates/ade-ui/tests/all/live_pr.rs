use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Duration, Instant};

use ade_core::forge::PrState;
use ade_core::{BusEvent, BusRecv, EventBus, Project, SessionId, TaskSession};
use ade_ui::cockpit::{Cockpit, PanelTab};
use ade_ui::ids;
use gpui_kit::test::TestWindowExt;
use gpui_kit::{Entity, TestAppContext, VisualTestContext};

use crate::support::settings::click;
use crate::support::{cockpit, frame, open_on, use_plain_shell};

const PATIENCE: Duration = Duration::from_secs(300);
const LOOKS_EVERY: Duration = Duration::from_millis(200);

fn told(name: &str) -> String {
    std::env::var(name).unwrap_or_else(|_| panic!("{name} is not said"))
}

fn git(root: &Path, args: &[&str]) -> String {
    let done = Command::new("/usr/bin/git")
        .args(args)
        .current_dir(root)
        .output()
        .unwrap();
    let complaint = String::from_utf8_lossy(&done.stderr);
    assert!(done.status.success(), "git {args:?}: {complaint}");
    String::from_utf8_lossy(&done.stdout).trim().to_owned()
}

fn wait(
    cx: &mut VisualTestContext,
    what: &str,
    mut done: impl FnMut(&mut VisualTestContext) -> bool,
) {
    let began = Instant::now();
    loop {
        cx.executor().advance_clock(LOOKS_EVERY);
        frame(cx);
        if done(cx) {
            println!("{what}: after {} s", began.elapsed().as_secs());
            return;
        }
        assert!(began.elapsed() < PATIENCE, "waited in vain for {what}");
        std::thread::sleep(LOOKS_EVERY);
    }
}

fn step(cx: &mut VisualTestContext, id: &'static str) -> Option<String> {
    cx.update(|window, _| {
        let step = window.try_find(id)?;
        let is_ready = step.disabled() != Some(true);
        let label = step.label().map(ToOwned::to_owned);
        label.filter(|_| is_ready)
    })
}

fn chat_in(cockpit: &Entity<Cockpit>, root: &Path, cx: &mut VisualTestContext) -> SessionId {
    let project = cockpit.update(cx, |cockpit, cx| {
        cockpit.register_project(Project::new("playground", root), cx)
    });
    let mut chat = TaskSession::new("Split by percent", "Split by percent", root);
    chat.project_id = Some(project);
    let id = chat.id;
    cockpit.update(cx, |cockpit, cx| {
        let told = BusRecv::Event(BusEvent::Session(std::sync::Arc::new(chat)));
        cockpit.receive(vec![told], cx);
        cockpit.open_session(id, cx);
        cockpit.show_panel(PanelTab::Changes, cx);
    });
    frame(cx);
    id
}

#[gpui_kit::test]
#[ignore = "needs a repository on GitHub, a clone of it and gh that is signed in"]
fn the_whole_way_goes_through_the_real_server(cx: &mut TestAppContext) {
    let root = PathBuf::from(told("USTA_LIVE_CLONE"))
        .canonicalize()
        .unwrap();
    let bus = EventBus::default();
    let (shell, cx) = open_on(cx, &bus);
    use_plain_shell(&shell, cx);
    let home = tempfile::tempdir().unwrap();
    let cockpit = cockpit(&shell, cx);
    let place = home.path().to_owned();
    cockpit.update(cx, |cockpit, cx| cockpit.use_home(place, cx));
    let session = chat_in(&cockpit, &root, cx);
    cockpit.update(cx, |cockpit, cx| cockpit.follow_the_prs_of_this_mac(cx));

    wait(cx, "the log of the red check", |cx| {
        step(cx, ids::CHANGES_PR).as_deref() == Some("Ask Claude to fix")
    });
    click(ids::CHANGES_PR, cx);
    let given = |cx: &mut VisualTestContext| {
        shell.read_with(cx, |shell, cx| shell.session().read(cx).attached(session))
    };
    wait(cx, "the log in the message box", |cx| !given(cx).is_empty());
    let log = std::fs::read_to_string(&given(cx)[0]).unwrap();
    assert!(log.contains("Actual: 99"), "{log}");

    std::fs::write(
        root.join("forge/split.sh"),
        "split() { echo $(( $1 * $2 / 100 )); }\n",
    )
    .unwrap();
    git(&root, &["commit", "--quiet", "-am", "fix: the last cent"]);
    git(&root, &["push", "--quiet"]);
    let fixed = git(&root, &["rev-parse", "HEAD"]);
    cockpit.update(cx, |cockpit, cx| cockpit.refresh_git(&root, cx));

    wait(cx, "the green checks", |cx| {
        step(cx, ids::CHANGES_PR).as_deref() == Some("Merge")
    });
    click(ids::CHANGES_PR, cx);
    wait(cx, "the ways of the repository", |cx| {
        step(cx, ids::PR_MERGES).is_some()
    });
    click(ids::PR_MERGES, cx);
    wait(cx, "the word of the server that it is merged", |cx| {
        step(cx, ids::CHANGES_PR).as_deref() == Some("End session")
    });
    cockpit.read_with(cx, |cockpit, _| {
        let seen = cockpit.pr_of(session).unwrap().seen.clone().unwrap();
        assert_eq!((seen.state, seen.head), (PrState::Merged, fixed.clone()));
    });

    std::fs::write(root.join("notes.txt"), "not committed yet\n").unwrap();
    click(ids::CHANGES_PR, cx);
    wait(cx, "the session in the archive", |cx| {
        cockpit.read_with(cx, |cockpit, _| {
            let known = cockpit.known_session(session);
            known.is_some_and(|session| session.archived)
        })
    });
    let kept = std::fs::read_to_string(root.join("notes.txt")).unwrap();
    assert_eq!(kept, "not committed yet\n");
    assert_eq!(git(&root, &["rev-parse", "HEAD"]), fixed);
}
