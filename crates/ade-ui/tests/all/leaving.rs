use std::cell::Cell;
use std::path::Path;
use std::process::Command;
use std::rc::Rc;
use std::sync::Arc;
use std::time::Duration;

use ade_core::{EventBus, Stage, TaskSession, TraceEvent, TraceKind};
use ade_ui::quit;
use ade_ui::storage::{self, Stored};
use gpui_kit::TestAppContext;
use tokio::runtime::{Builder, Runtime};

pub struct Scene {
    pub runtime: Runtime,
    pub stored: Arc<Stored>,
    pub bus: EventBus,
    pub said: TraceEvent,
    pub folder: tempfile::TempDir,
}

fn in_the_file(folder: &Path, statement: &str) {
    let done = Command::new("/usr/bin/sqlite3")
        .arg(folder.join("usta.db"))
        .arg(statement)
        .status()
        .unwrap();
    assert!(done.success());
}

pub fn with_a_store() -> Scene {
    let folder = tempfile::tempdir().unwrap();
    let runtime = Builder::new_multi_thread()
        .worker_threads(1)
        .enable_all()
        .build()
        .unwrap();
    let bus = EventBus::new(64);
    let path = folder.path().join("usta.db");
    let started = storage::start(runtime.handle(), bus.clone(), path);
    let stored = Arc::new(runtime.block_on(started).unwrap().unwrap());
    let session = TaskSession::new("s", "", "/work");
    let said = TraceEvent::new(
        session.id,
        Stage::Direct,
        "claude",
        TraceKind::Message,
        "Hi",
    );
    Scene {
        runtime,
        stored,
        bus,
        said: said.finished(),
        folder,
    }
}

pub fn with_a_store_that_refuses() -> Scene {
    let scene = with_a_store();
    in_the_file(
        scene.folder.path(),
        "ALTER TABLE trace_events RENAME TO away",
    );
    scene.bus.publish_trace(scene.said.clone());
    scene
}

fn leave(stage: &Scene, cx: &mut TestAppContext) -> Rc<Cell<Option<bool>>> {
    cx.executor().allow_parking();
    let saved = cx.update(|cx| quit::saved(Arc::clone(&stage.stored), cx));
    let told = Rc::new(Cell::new(None));
    let tell = Rc::clone(&told);
    cx.spawn(async move |_| tell.set(Some(saved.await)))
        .detach();
    told
}

fn wait(cx: &mut TestAppContext, steps: usize, told: &Cell<Option<bool>>) {
    for _ in 0..steps {
        cx.run_until_parked();
        if told.get().is_some() {
            return;
        }
        std::thread::sleep(Duration::from_millis(40));
        cx.executor().advance_clock(Duration::from_millis(100));
    }
    cx.run_until_parked();
}

#[gpui_kit::test]
fn leaving_waits_until_a_store_in_trouble_has_taken_everything(cx: &mut TestAppContext) {
    let stage = with_a_store_that_refuses();
    let told = leave(&stage, cx);
    wait(cx, 5, &told);
    assert_eq!(told.get(), None);

    in_the_file(
        stage.folder.path(),
        "ALTER TABLE away RENAME TO trace_events",
    );
    wait(cx, 20, &told);
    assert_eq!(told.get(), Some(true));
    let kept = stage.stored.store.trace_events(stage.said.session_id);
    assert_eq!(kept.unwrap(), std::slice::from_ref(&stage.said));
    stage.runtime.shutdown_background();
}

#[gpui_kit::test]
fn leaving_does_not_wait_for_ever(cx: &mut TestAppContext) {
    let stage = with_a_store_that_refuses();
    let told = leave(&stage, cx);
    wait(cx, 60, &told);
    assert_eq!(told.get(), Some(false));
    stage.runtime.shutdown_background();
}

#[gpui_kit::test(iterations = 8)]
fn what_is_read_at_the_last_moment_is_written_too(cx: &mut TestAppContext) {
    cx.executor().allow_parking();
    let stage = with_a_store();
    let (bus, said) = (stage.bus.clone(), stage.said.clone());
    cx.update(|cx| {
        quit::save_first(Arc::clone(&stage.stored), cx);
        let hears_out = move || {
            bus.publish_trace(said.clone());
        };
        quit::hear_out_first(hears_out, cx);
    });
    let ready = cx.update(|cx| quit::ready_to_leave(cx)).unwrap();
    let left = Rc::new(Cell::new(None));
    let tell = Rc::clone(&left);
    cx.spawn(async move |_| {
        ready.await;
        tell.set(Some(true));
    })
    .detach();
    wait(cx, 60, &left);
    assert_eq!(left.get(), Some(true));
    let kept = stage.stored.store.trace_events(stage.said.session_id);
    assert_eq!(kept.unwrap(), std::slice::from_ref(&stage.said));
    stage.runtime.shutdown_background();
}

#[gpui_kit::test]
fn leaving_waits_until_the_runs_have_given_the_devices_back(cx: &mut TestAppContext) {
    cx.executor().allow_parking();
    assert!(cx.update(|cx| quit::ready_to_leave(cx)).is_none());
    let (give_back, given_back) = std::sync::mpsc::channel();
    let given_back = std::sync::Mutex::new(given_back);
    cx.update(|cx| {
        quit::end_runs_first(move || given_back.lock().unwrap().recv().is_ok(), cx);
    });
    let ready = cx.update(|cx| quit::ready_to_leave(cx)).unwrap();
    let left = Rc::new(Cell::new(None));
    let tell = Rc::clone(&left);
    cx.spawn(async move |_| {
        ready.await;
        tell.set(Some(true));
    })
    .detach();

    std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(300));
        give_back.send(()).unwrap();
    });
    let begun = std::time::Instant::now();
    wait(cx, 60, &left);

    assert_eq!(left.get(), Some(true));
    assert!(
        begun.elapsed() >= Duration::from_millis(300),
        "it did not wait"
    );
}

#[gpui_kit::test]
fn what_is_given_back_at_the_end_waits_for_no_free_place_in_the_queue(_: &mut TestAppContext) {
    let (tell, told) = std::sync::mpsc::channel();
    let retired = quit::at_once(move || tell.send(()).unwrap());
    let given_back = told.recv_timeout(Duration::from_secs(10));
    assert!(given_back.is_ok(), "it only waits in the queue");
    let runtime = Builder::new_current_thread().build().unwrap();
    runtime.block_on(retired);
}

#[gpui_kit::test]
fn what_was_written_before_leaving_is_not_written_again(cx: &mut TestAppContext) {
    let stage = with_a_store();
    stage.bus.publish_trace(stage.said.clone());
    let told = leave(&stage, cx);
    wait(cx, 60, &told);
    assert_eq!(told.get(), Some(true));

    in_the_file(
        stage.folder.path(),
        "ALTER TABLE trace_events RENAME TO away",
    );
    let stored = Arc::clone(&stage.stored);
    assert!(
        stage.runtime.block_on(storage::put_away(stored)),
        "the last step asks nothing more of the store"
    );
    stage.runtime.shutdown_background();
}

#[gpui_kit::test]
fn no_long_tidying_begins_while_usta_leaves(cx: &mut TestAppContext) {
    let stage = with_a_store();
    in_the_file(
        stage.folder.path(),
        "CREATE TABLE gone (words); \
         WITH RECURSIVE every(n) AS (SELECT 1 UNION ALL SELECT n + 1 FROM every WHERE n < 8) \
         INSERT INTO gone SELECT randomblob(1000000) FROM every; DROP TABLE gone",
    );
    let told = leave(&stage, cx);
    wait(cx, 60, &told);
    assert_eq!(told.get(), Some(true));
    let file = stage.folder.path().join("usta.db");
    let whole = file.metadata().unwrap().len();
    assert!(!stage.stored.store.give_space_back().unwrap());
    assert_eq!(file.metadata().unwrap().len(), whole);
    let next = ade_core::Store::open(&file).unwrap();
    assert!(next.give_space_back().unwrap(), "the next start does it");
    stage.runtime.shutdown_background();
}

#[gpui_kit::test]
fn what_comes_after_the_first_write_is_written_by_the_last(cx: &mut TestAppContext) {
    let stage = with_a_store();
    let told = leave(&stage, cx);
    wait(cx, 60, &told);
    assert_eq!(told.get(), Some(true));

    let rename = |from: &str, to: &str| {
        let words = format!("ALTER TABLE {from} RENAME TO {to}");
        in_the_file(stage.folder.path(), &words);
    };
    rename("trace_events", "away");
    stage.bus.publish_trace(stage.said.clone());
    let last = || {
        let stored = Arc::clone(&stage.stored);
        stage.runtime.block_on(storage::put_away(stored))
    };
    assert!(!last(), "it is not written, and the last step knows it");
    rename("away", "trace_events");
    assert!(last());
    let kept = stage.stored.store.trace_events(stage.said.session_id);
    assert_eq!(kept.unwrap(), std::slice::from_ref(&stage.said));
    stage.runtime.shutdown_background();
}
