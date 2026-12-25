use std::path::Path;
use std::sync::Arc;

use ade_core::{
    AgentStatus, BusEvent, Project, SessionChange, Stage, Store, TraceEvent, TraceKind,
};
use ade_ui::{ids, toasts};
use gpui_kit::{TestAppContext, VisualTestContext};

use crate::support::settings::click;
use crate::support::stored::{Stand, files, stand, stand_at_a_host};
use crate::support::wakeups::let_cards_rest;
use crate::support::{self, frame, wait_until};

pub fn hurt(file: &Path) {
    let damage = "PRAGMA writable_schema=ON; \
                  UPDATE sqlite_master SET rootpage=99999 WHERE name='trace_events'; \
                  PRAGMA schema_version=4242;";
    let hurt = std::process::Command::new("/usr/bin/sqlite3")
        .arg("-unsafe-testing")
        .args(["-cmd", ".timeout 60000"])
        .arg(file)
        .arg(damage)
        .status()
        .unwrap();
    assert!(hurt.success());
}

#[gpui_kit::test]
fn damage_met_while_reading_is_told_once_in_plain_words(cx: &mut TestAppContext) {
    let (stand, cx) = stand(cx);
    stand.opens(cx);
    let shop = Project::new("shop", "/work/shop");
    let done = support::session(&shop, "Old one", AgentStatus::Done);
    let events = [
        BusEvent::Project(Arc::new(shop)),
        BusEvent::Session(Arc::new(done.clone())),
    ];
    Store::open(&stand.file()).unwrap().record(&events).unwrap();
    for event in events {
        stand.bus.publish(event);
    }
    wait_until(cx, "the session to be known", |cx| {
        stand
            .cockpit
            .read_with(cx, |cockpit, _| cockpit.state().session(done.id).is_some())
    });
    hurt(&stand.file());

    stand
        .cockpit
        .update(cx, |cockpit, cx| cockpit.archive_session(done.id, true, cx));

    let told = |cx: &mut VisualTestContext| {
        stand.cockpit.update(cx, |cockpit, cx| {
            let fault = cockpit.fault_of_the_app(cx)?;
            Some(fault.headline().to_owned())
        })
    };
    wait_until(cx, "the damage to be told", |cx| told(cx).is_some());
    assert_eq!(
        told(cx).as_deref(),
        Some("A part of your session history is damaged"),
        "only reading failed, so nobody says that nothing is saved"
    );
    let toasts = cx.update(|_, cx| toasts::shown(cx));
    assert!(toasts.is_empty(), "said twice");
    let_cards_rest(cx);
    click(ids::BAR_FAULT, cx);
    click(ids::STRIP_CLOSE, cx);
    assert_eq!(told(cx), None, "it may be put away");
}

#[gpui_kit::test]
fn one_row_that_cannot_be_read_is_not_a_damaged_history(cx: &mut TestAppContext) {
    let (stand, cx) = stand(cx);
    stand.opens(cx);
    let shop = Project::new("shop", "/work/shop");
    let done = support::session(&shop, "Old one", AgentStatus::Done);
    let events = [
        BusEvent::Project(Arc::new(shop)),
        BusEvent::Session(Arc::new(done.clone())),
    ];
    Store::open(&stand.file()).unwrap().record(&events).unwrap();
    let spoils = "UPDATE sessions SET tasks = '{ oops'";
    let spoiled = std::process::Command::new("/usr/bin/sqlite3")
        .arg(stand.file())
        .arg(spoils)
        .status()
        .unwrap();
    assert!(spoiled.success());
    stand.bus.publish(events[0].clone());
    wait_until(cx, "the project to be known", |cx| {
        stand
            .cockpit
            .read_with(cx, |cockpit, _| !cockpit.state().projects().is_empty())
    });
    let store = Arc::new(Store::open(&stand.file()).unwrap());
    assert!(store.sessions().is_err(), "the row is spoiled");
    stand
        .cockpit
        .update(cx, |cockpit, cx| cockpit.use_store(store, cx));
    wait_until(cx, "the row to be met", |cx| {
        !cx.update(|_, cx| toasts::shown(cx)).is_empty()
    });
    let told = stand.cockpit.update(cx, |cockpit, cx| {
        cockpit
            .fault_of_the_app(cx)
            .map(|fault| fault.headline().to_owned())
    });
    assert_eq!(told, None, "the file is whole, new messages are saved");
    let toasts = cx.update(|_, cx| toasts::shown(cx));
    assert!(
        !toasts[0].message().contains("json"),
        "{}",
        toasts[0].message()
    );
}

#[gpui_kit::test]
fn a_history_damaged_at_work_has_a_way_out_and_keeps_what_is_open(cx: &mut TestAppContext) {
    let (stand, cx) = stand(cx);
    has_a_way_out(&stand, cx);
}

#[gpui_kit::test]
fn a_history_damaged_under_a_host_has_the_same_way_out(cx: &mut TestAppContext) {
    let (stand, cx) = stand_at_a_host(cx);
    has_a_way_out(&stand, cx);
}

fn has_a_way_out(stand: &Stand, cx: &mut VisualTestContext) {
    stand.opens(cx);
    let shop = Project::new("shop", "/work/shop");
    let session = support::session(&shop, "Fix the total", AgentStatus::Idle);
    stand.bus.publish(BusEvent::Project(Arc::new(shop.clone())));
    stand
        .bus
        .publish(BusEvent::Session(Arc::new(session.clone())));
    let known = |cx: &mut VisualTestContext| {
        stand.cockpit.read_with(cx, |cockpit, _| {
            cockpit.state().session(session.id).is_some()
        })
    };
    wait_until(cx, "the session to be known", |cx| known(cx));
    let stored = || Store::open(&stand.file()).unwrap().session(session.id);
    wait_until(cx, "the session to be stored", |_| {
        stored().unwrap().is_some()
    });
    let said = TraceEvent::new(
        session.id,
        Stage::Direct,
        "claude",
        TraceKind::Message,
        "The total is right now",
    );
    stand.bus.publish(BusEvent::Trace(Arc::new(said.clone())));
    wait_until(cx, "the answer to be shown", |cx| {
        stand.cockpit.read_with(cx, |cockpit, _| {
            let timeline = cockpit.state().timeline(session.id);
            timeline.is_some_and(|timeline| timeline.event(said.id).is_some())
        })
    });
    hurt(&stand.file());
    let change = SessionChange::Model("Opus".to_owned());
    let changed = change.on(&session).unwrap();
    stand.bus.publish(match stand.host {
        Some(_) => BusEvent::Change(session.id, Arc::new(change)),
        None => BusEvent::Session(Arc::new(changed)),
    });
    let told = |cx: &mut VisualTestContext| {
        stand.cockpit.update(cx, |cockpit, cx| {
            let fault = cockpit.fault_of_the_app(cx)?;
            Some((fault.headline().to_owned(), fault.answer()))
        })
    };
    wait_until(cx, "the damage to be told", |cx| {
        cx.executor()
            .advance_clock(std::time::Duration::from_secs(4));
        told(cx).is_some()
    });
    assert_eq!(
        told(cx),
        Some((
            "Your session history was damaged".to_owned(),
            Some("Start a new history")
        ))
    );
    frame(cx);

    click(ids::BAR_FAULT, cx);
    click(ids::fault_main(ids::STRIP), cx);

    wait_until(cx, "the damage to be over", |cx| {
        cx.executor()
            .advance_clock(std::time::Duration::from_secs(6));
        told(cx).is_none()
    });
    assert!(known(cx), "nothing on screen went away");
    let told_beside = cx.update(|_, cx| toasts::shown(cx));
    for toast in &told_beside {
        assert!(!toast.message().contains("sqlite"), "{}", toast.message());
    }
    wait_until(cx, "the change to be stored", |_| {
        let kept = stored().unwrap();
        kept.is_some_and(|kept| kept.model.as_deref() == Some("Opus"))
    });
    assert_eq!(files(stand.folder.path()).len(), 2);
    let fresh = Store::open(&stand.file()).unwrap();
    let told = fresh.trace_events(session.id).unwrap();
    assert_eq!(told.len(), 1, "what was said before goes along");
    assert_eq!(told[0].id, said.id);
}
