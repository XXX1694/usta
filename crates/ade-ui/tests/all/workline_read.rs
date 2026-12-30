use std::path::Path;
use std::process::Command;
use std::sync::Arc;
use std::time::Duration;

use ade_core::{AgentStatus, BusEvent, Store, TraceKind};
use gpui_kit::TestAppContext;

use crate::pages::{in_time, spoken};
use crate::support::{cockpit, feed, frame, open, open_session, project, session};

const READ_AGAIN_WITHIN: Duration = Duration::from_secs(6);

fn does(database: &Path, act: &str) {
    let mut sqlite = Command::new("/usr/bin/sqlite3");
    let done = sqlite.arg(database).arg(act).status().unwrap();
    assert!(done.success(), "{act}");
}

#[gpui_kit::test]
fn a_line_that_could_not_be_read_is_read_again(cx: &mut TestAppContext) {
    let folder = tempfile::tempdir().unwrap();
    let database = folder.path().join("usta.db");
    let store = Arc::new(Store::open(&database).unwrap());
    let harbor = project("harbor_app");
    let chat = session(&harbor, "Biometric unlock", AgentStatus::Idle);
    let id = chat.id;
    let asked = ["Lock it", "Test it", "Send it"];
    let asked = asked.map(|words| spoken(&chat, TraceKind::Prompt, words.to_owned()));
    let known = vec![
        BusEvent::Project(Arc::new(harbor)),
        BusEvent::Session(Arc::new(chat)),
    ];
    store.record(&known).unwrap();
    let asked = in_time(asked.into()).into_iter();
    let asked: Vec<BusEvent> = asked.map(|it| BusEvent::Trace(Arc::new(it))).collect();
    store.record(&asked).unwrap();
    does(&database, "ALTER TABLE trace_events RENAME TO elsewhere");

    let (shell, cx) = open(cx, None);
    let cockpit = cockpit(&shell, cx);
    cockpit.update(cx, |cockpit, cx| cockpit.use_store(store, cx));
    feed(&shell, cx, known);
    open_session(&shell, cx, id);
    let requests = |cx: &mut gpui_kit::VisualTestContext| {
        cockpit.read_with(cx, |cockpit, _| {
            cockpit.line_of(id).map(|line| line.requests().len())
        })
    };
    assert_eq!(requests(cx), None, "the history cannot be read");

    does(&database, "ALTER TABLE elsewhere RENAME TO trace_events");
    cx.executor().advance_clock(READ_AGAIN_WITHIN);
    frame(cx);
    assert_eq!(requests(cx), Some(3));
}

#[gpui_kit::test]
fn a_line_that_never_becomes_readable_stops_trying(cx: &mut TestAppContext) {
    let folder = tempfile::tempdir().unwrap();
    let database = folder.path().join("usta.db");
    let store = Arc::new(Store::open(&database).unwrap());
    let harbor = project("harbor_app");
    let chat = session(&harbor, "Biometric unlock", AgentStatus::Idle);
    let id = chat.id;
    let asked = ["Lock it", "Test it", "Send it"];
    let asked = asked.map(|words| spoken(&chat, TraceKind::Prompt, words.to_owned()));
    let known = vec![
        BusEvent::Project(Arc::new(harbor)),
        BusEvent::Session(Arc::new(chat)),
    ];
    store.record(&known).unwrap();
    let asked = in_time(asked.into()).into_iter();
    let asked: Vec<BusEvent> = asked.map(|it| BusEvent::Trace(Arc::new(it))).collect();
    store.record(&asked).unwrap();
    does(&database, "ALTER TABLE trace_events RENAME TO elsewhere");

    let (shell, cx) = open(cx, None);
    let cockpit = cockpit(&shell, cx);
    cockpit.update(cx, |cockpit, cx| cockpit.use_store(store, cx));
    feed(&shell, cx, known);
    open_session(&shell, cx, id);
    let requests = |cx: &mut gpui_kit::VisualTestContext| {
        cockpit.read_with(cx, |cockpit, _| {
            cockpit.line_of(id).map(|line| line.requests().len())
        })
    };
    for wait in [6, 16, 61, 600] {
        cx.executor().advance_clock(Duration::from_secs(wait));
        frame(cx);
        assert_eq!(requests(cx), None, "after {wait}s");
    }

    does(&database, "ALTER TABLE elsewhere RENAME TO trace_events");
    cx.executor().advance_clock(Duration::from_secs(300));
    frame(cx);
    assert_eq!(requests(cx), None, "stopped retrying once attempts ran out");
}
