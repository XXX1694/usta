use std::os::unix::fs::PermissionsExt as _;
use std::sync::Arc;
use std::time::{Duration, Instant};

use ade_core::{AgentStatus, BusEvent, SessionId, wire};
use ade_host::wire::{ToHost, ToWindow};
use ade_host::{Frame, Roll};
use ade_ui::menu_bar::says::Press;
use ade_ui::menu_bar::talks::{Bar, talks};
use ade_ui::menu_bar::{Door, is_wanted, may_be_lit, opens_on};
use ade_ui::{ids, prefs};
use gpui_kit::test::TestWindowExt as _;
use gpui_kit::{TestAppContext, px, size};
use tokio::io::{AsyncWriteExt as _, duplex};
use tokio::sync::mpsc::unbounded_channel;

use crate::menu_bar::{command, one, replies, said, session, waits};
use crate::support::{cockpit, feed, frame, open, project, session as stored};

const PATIENCE: Duration = Duration::from_secs(60);

#[derive(Default)]
struct Seen {
    rolls: Vec<Roll>,
    opened: Vec<Option<SessionId>>,
}

impl Bar for Seen {
    fn shows(&mut self, roll: Roll) {
        self.rolls.push(roll);
    }

    fn opens(&mut self, session: Option<SessionId>) {
        self.opened.push(session);
    }
}

#[tokio::test]
async fn the_sign_shows_every_roll_of_the_host_and_sends_an_answer_as_a_window_does() {
    let (mut host, at_the_sign) = duplex(64 * 1024);
    let (from_the_host, to_the_host) = tokio::io::split(at_the_sign);
    let (presses, pressed) = unbounded_channel();
    let totals = session("Totals", AgentStatus::NeedsYou);
    let card = command(&totals, "frobnicate --all");
    let roll = one(1, waits(&totals, Some(Arc::clone(&card))));
    let noise = ToWindow::Event(wire::write(&BusEvent::Trace(card)).unwrap());
    for said in [noise, ToWindow::Guests(2), ToWindow::Roll(roll.clone())] {
        let frame = said.frame().unwrap().bytes().unwrap();
        host.write_all(&frame).await.unwrap();
    }
    let reply = replies(&said(&roll)).remove(0);
    presses.send(Press::Opens(Some(totals.id))).unwrap();
    presses.send(Press::Replies(reply.clone())).unwrap();
    let talking = tokio::spawn(async move {
        let mut seen = Seen::default();
        let ended = talks(from_the_host, to_the_host, pressed, &mut seen).await;
        (ended.is_ok(), seen)
    });
    let frame = Frame::read(&mut host).await.unwrap().unwrap();
    let Some(ToHost::Publish(number, written)) = ToHost::read(&frame).unwrap() else {
        panic!("the sign says only answers");
    };
    assert_eq!(number, 1);
    let BusEvent::Reply(sent) = wire::read(&written).unwrap() else {
        panic!("an answer is a reply");
    };
    assert_eq!(*sent, reply);
    host.write_all(
        &ToWindow::Roll(Roll::default())
            .frame()
            .unwrap()
            .bytes()
            .unwrap(),
    )
    .await
    .unwrap();
    drop(host);
    let (ended_well, seen) = talking.await.unwrap();
    assert!(ended_well, "the host going away is no fault");
    assert_eq!(seen.rolls, [roll, Roll::default()]);
    assert_eq!(seen.opened, [Some(totals.id)]);
    drop(presses);
}

#[test]
fn usta_is_opened_as_a_new_instance_of_its_bundle_or_apart_from_the_sign() {
    let session = SessionId::new();
    let words = |door: &Door, session| {
        let (program, words) = door.words(session);
        let words = words.iter().map(|word| word.to_string_lossy().into_owned());
        (program.display().to_string(), words.collect::<Vec<_>>())
    };
    let bundled = Door {
        program: "/Applications/Usta.app/Contents/MacOS/Usta".into(),
        data: None,
    };
    let (program, said) = words(&bundled, None);
    assert_eq!(program, "/usr/bin/open");
    assert_eq!(said, ["-n", "-a", "/Applications/Usta.app"]);
    let (_, said) = words(&bundled, Some(session));
    let shown = session.to_string();
    assert_eq!(said[3..], ["--args", "--show", shown.as_str()]);
    let loose = Door {
        program: "/work/usta/target/debug/ade-ui".into(),
        data: Some("/tmp/usta/test.db".into()),
    };
    let (program, said) = words(&loose, Some(session));
    assert_eq!(program, "/bin/sh");
    assert_eq!(said[0], "-c");
    assert!(
        said[1].ends_with('&'),
        "its parent is not the sign: {}",
        said[1]
    );
    let rest = [
        "/work/usta/target/debug/ade-ui",
        "--data",
        "/tmp/usta/test.db",
        "--show",
        shown.as_str(),
    ];
    assert_eq!(said[2..], rest);
    let beside = Door {
        program: "/work/Usta.app/Contents/Helpers/Usta".into(),
        data: None,
    };
    assert_eq!(
        words(&beside, None).0,
        "/bin/sh",
        "only the program of a bundle"
    );
}

#[gpui_kit::test]
fn usta_opened_from_the_sign_stands_on_the_session_once_it_is_known(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let harbor = project("harbor");
    let asks = stored(&harbor, "Face ID", AgentStatus::NeedsYou);
    let other = stored(&harbor, "Prices", AgentStatus::Working);
    let wished = cockpit(&shell, cx);
    cx.update(|_, cx| opens_on(asks.id, &wished, cx));
    feed(&shell, cx, vec![BusEvent::Project(Arc::new(harbor))]);
    feed(&shell, cx, vec![BusEvent::Session(Arc::new(other.clone()))]);
    let shown = |cx: &mut gpui_kit::VisualTestContext| {
        wished.read_with(cx, |cockpit, _| cockpit.shown_session())
    };
    assert_eq!(shown(cx), None, "the wished session is not known yet");
    feed(&shell, cx, vec![BusEvent::Session(Arc::new(asks.clone()))]);
    assert_eq!(shown(cx), Some(asks.id));
    wished.update(cx, |cockpit, cx| cockpit.open_session(other.id, cx));
    feed(&shell, cx, vec![BusEvent::Session(Arc::new(asks.clone()))]);
    assert_eq!(shown(cx), Some(other.id), "the wish is fulfilled once");
}

#[test]
fn a_window_started_apart_from_the_sign_gets_its_wishes_whole_and_another_parent() {
    let folder = tempfile::tempdir().unwrap();
    let root = folder.path().canonicalize().unwrap();
    let (program, told) = (root.join("a window"), root.join("told"));
    let script = format!(
        "#!/bin/sh\n{{ printf '%s\\n' \"$PPID\" \"$@\"; }} > '{0}.new'\nmv '{0}.new' '{0}'\n",
        told.display()
    );
    std::fs::write(&program, script).unwrap();
    std::fs::set_permissions(&program, std::fs::Permissions::from_mode(0o755)).unwrap();
    let store = root.join("it's a \"store\" $HOME.db");
    let door = Door {
        program,
        data: Some(store.clone()),
    };
    let session = SessionId::new();
    door.opens(Some(session)).unwrap();
    let begun = Instant::now();
    let said = loop {
        if let Ok(said) = std::fs::read_to_string(&told) {
            break said;
        }
        assert!(begun.elapsed() < PATIENCE, "the window was not started");
        std::thread::sleep(Duration::from_millis(10));
    };
    let mut said = said.lines();
    let parent: u32 = said.next().unwrap().parse().unwrap();
    assert_ne!(parent, std::process::id(), "it is no child of the sign");
    let (store, shown) = (store.display().to_string(), session.to_string());
    let wishes: Vec<&str> = said.collect();
    assert_eq!(wishes, ["--data", store.as_str(), "--show", shown.as_str()]);
}

#[gpui_kit::test]
fn the_switch_stands_in_settings_off_and_only_a_real_window_asks_for_the_sign(
    cx: &mut TestAppContext,
) {
    let (shell, cx) = open(cx, None);
    cx.simulate_resize(size(px(1440.), px(4000.)));
    let settings = cockpit(&shell, cx);
    settings.update(cx, |cockpit, cx| cockpit.show_settings(cx));
    frame(cx);
    let worn = |cx: &mut gpui_kit::VisualTestContext| {
        settings.read_with(cx, |cockpit, cx| {
            let terminals = cockpit.terminals().read(cx);
            let outfit = terminals.outfit("/tmp/usta/worktrees".into(), Default::default(), cx);
            (prefs::current(cx).menu_bar, is_wanted(cx), outfit.menu_bar)
        })
    };
    cx.update(|_, cx| may_be_lit(cx));
    assert_eq!(
        worn(cx),
        (None, false, false),
        "nobody chose yet, and the sign is off until somebody does"
    );
    assert!(cx.update(|window, _| {
        window
            .try_find(ids::setting_name("Sign in the menu bar"))
            .is_some()
    }));
    cx.update(|window, cx| window.click(ids::SETTINGS_MENU_BAR, cx));
    frame(cx);
    assert_eq!(
        worn(cx),
        (Some(true), true, true),
        "the person turned it on"
    );
    cx.update(|window, cx| window.click(ids::SETTINGS_MENU_BAR, cx));
    frame(cx);
    assert_eq!(worn(cx), (Some(false), false, false));
}

#[gpui_kit::test]
fn a_window_of_a_test_asks_for_no_sign_even_when_the_switch_is_on(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let home = cockpit(&shell, cx);
    cx.update(|_, cx| prefs::change(cx, |prefs| prefs.menu_bar = Some(true)));
    let worn = |cx: &mut gpui_kit::VisualTestContext| {
        home.read_with(cx, |cockpit, cx| {
            let terminals = cockpit.terminals().read(cx);
            let outfit = terminals.outfit("/tmp/usta/worktrees".into(), Default::default(), cx);
            (is_wanted(cx), outfit.menu_bar)
        })
    };
    assert_eq!(worn(cx), (false, false), "a test is no window of a person");
    cx.update(|_, cx| may_be_lit(cx));
    assert_eq!(worn(cx), (true, true));
}
