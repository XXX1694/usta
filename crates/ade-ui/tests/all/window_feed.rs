use std::sync::Arc;
use std::time::Duration;

use ade_core::{AgentStatus, BusEvent, EventBus, TaskSession, TraceEvent, TraceKind, TracePayload};
use ade_ui::cockpit::CenterView;
use ade_ui::{ids, prefs};
use gpui_kit::TestAppContext;
use gpui_kit::test::TestWindowExt;

use crate::support::wakeups::live_for;
use crate::support::{feed, frame, open, open_on, open_session, project, session, trace, world};

const A_FILE_OPENS: Duration = Duration::from_millis(450);

fn said(session: &TaskSession, text: &str) -> TraceEvent {
    trace(session, TraceKind::Message, text).finished()
}

#[gpui_kit::test]
fn events_published_on_the_bus_reach_the_window(cx: &mut TestAppContext) {
    let bus = EventBus::new(64);
    let (shell, cx) = open_on(cx, &bus);
    let (_, running, ready, events) = world();
    for event in events {
        bus.publish(event);
    }
    frame(cx);

    cx.update(|window, _| {
        assert!(window.find(ids::home_card(running.id)).visible());
        assert!(window.find(ids::home_card(ready.id)).visible());
        assert!(window.try_find(ids::TITLE_MISSED).is_none());
    });

    bus.publish_trace(said(&running, "flutter analyze"));
    bus.publish_trace(said(&running, "flutter test"));
    open_session(&shell, cx, running.id);
    shell.read_with(cx, |shell, cx| {
        assert_eq!(shell.session().read(cx).row_count(), 2);
        assert_eq!(shell.cockpit().read(cx).skipped_events(), 0);
    });
}

#[gpui_kit::test]
fn a_window_that_falls_behind_says_how_much_it_missed(cx: &mut TestAppContext) {
    let bus = EventBus::new(4);
    let (shell, cx) = open_on(cx, &bus);
    let (_, running, _, events) = world();
    for event in events {
        bus.publish(event);
    }
    frame(cx);

    for index in 0..12 {
        bus.publish_trace(said(&running, &format!("step {index}")));
    }
    frame(cx);

    shell.read_with(cx, |shell, cx| {
        let cockpit = shell.cockpit().read(cx);
        assert_eq!(cockpit.skipped_events(), 8);
        assert_eq!(cockpit.state().timeline(running.id).unwrap().len(), 4);
    });
    crate::support::wakeups::pass(8, cx);
    cx.update(|window, _| {
        let missed = window.find(ids::TITLE_MISSED);
        assert!(missed.visible());
        assert_eq!(missed.label(), Some("8 updates missed"));
        let bar = window.find(ids::BAR).bounds();
        assert!(
            bar.contains(&missed.bounds().center()),
            "it stands in the bar"
        );
    });
}

#[gpui_kit::test]
fn a_hidden_bar_still_comes_for_missed_updates(cx: &mut TestAppContext) {
    let bus = EventBus::new(4);
    let (shell, cx) = open_on(cx, &bus);
    cx.update(|_, cx| {
        prefs::change(cx, |prefs| prefs.status_bar = false);
    });
    let (_, running, _, events) = world();
    for event in events {
        bus.publish(event);
    }
    frame(cx);
    assert!(
        cx.update(|window, _| window.try_find(ids::BAR).is_none()),
        "the bar stays away while nothing is missed"
    );
    for index in 0..12 {
        bus.publish_trace(said(&running, &format!("step {index}")));
    }
    frame(cx);
    crate::support::wakeups::pass(8, cx);
    cx.update(|window, _| {
        let missed = window.find(ids::TITLE_MISSED);
        assert!(missed.visible());
        assert_eq!(missed.label(), Some("8 updates missed"));
        let bar = window.find(ids::BAR).bounds();
        assert!(
            bar.contains(&missed.bounds().center()),
            "the bar comes even where it is switched off"
        );
        assert!(
            window.try_find(ids::BAR_BRANCH).is_none()
                && window.try_find(ids::BAR_VERSION).is_none(),
            "a forced bar says only what is in the way"
        );
    });
    let _ = shell;
}

#[gpui_kit::test]
fn the_open_and_the_pinned_session_outlive_newer_finished_ones(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let harbor = project("harbor_app");
    let opened = session(&harbor, "Opened for reading", AgentStatus::Done);
    let pinned = session(&harbor, "Pinned for later", AgentStatus::Done);
    let unprotected = session(&harbor, "Nobody looks at this", AgentStatus::Done);
    feed(
        &shell,
        cx,
        vec![
            BusEvent::Project(Arc::new(harbor.clone())),
            BusEvent::Session(Arc::new(opened.clone())),
            BusEvent::Session(Arc::new(pinned.clone())),
            BusEvent::Session(Arc::new(unprotected.clone())),
        ],
    );
    open_session(&shell, cx, opened.id);
    let cockpit = shell.read_with(cx, |shell, _| shell.cockpit().clone());
    cockpit.update(cx, |cockpit, cx| cockpit.toggle_pin(pinned.id, cx));

    let finished = (0..10)
        .map(|index| {
            let done = session(&harbor, &format!("Task {index}"), AgentStatus::Done);
            BusEvent::Session(Arc::new(done))
        })
        .collect();
    feed(&shell, cx, finished);

    shell.read_with(cx, |shell, cx| {
        let cockpit = shell.cockpit().read(cx);
        assert_eq!(cockpit.view(), CenterView::Session);
        assert_eq!(cockpit.selected(), Some(opened.id));
        assert!(cockpit.is_pinned(pinned.id));
        assert!(cockpit.state().session(opened.id).is_some());
        assert!(cockpit.state().session(pinned.id).is_some());
        assert!(cockpit.state().session(unprotected.id).is_none());
        assert_eq!(cockpit.state().sessions().len(), 8);
    });
    cx.update(|window, _| assert!(window.find(ids::COMPOSER).visible()));
}

#[gpui_kit::test]
fn a_trimmed_timeline_keeps_one_row_per_item(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let (_, running, _, events) = world();
    feed(&shell, cx, events);
    open_session(&shell, cx, running.id);

    let mut step = 0;
    for batch in [700, 700, 150, 3, 500] {
        let events = (0..batch)
            .map(|_| {
                step += 1;
                BusEvent::Trace(Arc::new(said(&running, &format!("step {step}"))))
            })
            .collect();
        feed(&shell, cx, events);
        shell.read_with(cx, |shell, cx| {
            let timeline_len = shell
                .cockpit()
                .read(cx)
                .state()
                .timeline(running.id)
                .unwrap()
                .len();
            assert_eq!(shell.session().read(cx).row_count(), timeline_len);
        });
    }

    let last = trace(&running, TraceKind::Message, "Done with every step.").finished();
    let marker = last.id;
    feed(&shell, cx, vec![BusEvent::Trace(Arc::new(last))]);
    shell.read_with(cx, |shell, cx| {
        let timeline = shell.cockpit().read(cx).state().timeline(running.id);
        let timeline = timeline.unwrap();
        assert!(timeline.trimmed() > 0);
        assert!(timeline.len() <= 1_500);
        assert_eq!(timeline.items().last().unwrap().key(), marker);
        assert_eq!(shell.session().read(cx).row_count(), timeline.len());
    });
}

#[gpui_kit::test]
fn changes_follow_the_edits_of_the_open_session(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let (_, running, _, events) = world();
    feed(&shell, cx, events);
    let cockpit = shell.read_with(cx, |shell, _| shell.cockpit().clone());
    cockpit.update(cx, |cockpit, cx| cockpit.review_session(running.id, cx));
    frame(cx);
    cx.update(|window, _| {
        assert!(
            window
                .try_find(ids::changed_file("lib/auth.dart"))
                .is_none()
        )
    });

    for (path, diff) in [
        ("lib/auth.dart", "@@ -1 +1,2 @@\n+import 'port.dart';"),
        ("lib/port.dart", "@@ -0,0 +1 @@\n+abstract class Port {}"),
        ("lib/auth.dart", "@@ -9 +10 @@\n-old\n+new"),
    ] {
        let edit = trace(&running, TraceKind::FileEdit, path)
            .with_payload(TracePayload::FileEdit {
                path: path.to_owned(),
                added: 1,
                removed: 0,
                diff: diff.to_owned(),
            })
            .finished();
        feed(&shell, cx, vec![BusEvent::Trace(Arc::new(edit))]);
        live_for(A_FILE_OPENS, cx);
        cx.update(|window, _| assert!(window.find(ids::changed_file(path)).visible()));
    }
    cx.update(|window, _| {
        assert!(window.find(ids::changed_file("lib/port.dart")).visible());
        assert_eq!(window.find_all(ids::changed_file("lib/auth.dart")).len(), 1);
    });
}
