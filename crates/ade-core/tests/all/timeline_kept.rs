use std::sync::{Arc, Weak};

use ade_core::{
    GateStatus, PermissionDecision, QuestionAnswer, SessionId, Stage, Timeline, TimelineChange,
    TimelineItem, TraceEvent, TraceKind, TracePayload,
};

use crate::common::rows::{command, edit, event, push, row};

#[test]
fn cards_wait_for_the_user_until_they_are_answered() {
    let session = SessionId::new();
    let mut timeline = Timeline::default();
    let permission = |decision| TracePayload::Permission {
        request_id: "Bash:npm install".to_owned(),
        tool: "Bash".to_owned(),
        detail: "npm install".to_owned(),
        asked: None,
        decision,
        settled: None,
    };
    let asked = TraceEvent::new(
        session,
        Stage::Implementer,
        "claude",
        TraceKind::Permission,
        "Bash",
    )
    .with_payload(permission(None));
    push(&mut timeline, asked.clone());
    assert!(matches!(
        timeline.awaiting_user(),
        Some(TimelineItem::Permission(_))
    ));

    push(
        &mut timeline,
        asked
            .with_payload(permission(Some(PermissionDecision::AllowOnce)))
            .finished(),
    );
    assert!(timeline.awaiting_user().is_none());

    let question = |answer| TracePayload::Question {
        request_id: "question:trigger".to_owned(),
        question: "How should it be triggered?".to_owned(),
        options: vec!["Gesture".to_owned(), "Keyboard shortcut".to_owned()],
        several: None,
        answer,
        about: Vec::new(),
        settled: None,
    };
    let posed = TraceEvent::new(
        session,
        Stage::Planner,
        "claude",
        TraceKind::Question,
        "trigger",
    )
    .with_payload(question(None));
    push(&mut timeline, posed.clone());
    assert!(matches!(
        timeline.awaiting_user(),
        Some(TimelineItem::Question(_))
    ));
    push(
        &mut timeline,
        posed
            .with_payload(question(Some(QuestionAnswer::Skipped)))
            .finished(),
    );
    assert!(timeline.awaiting_user().is_none());
    assert_eq!(timeline.len(), 2);

    let gate =
        event(session, TraceKind::GateCheck, "flutter analyze").with_payload(TracePayload::Gate {
            check: "analyze".to_owned(),
            command: "flutter analyze".to_owned(),
            status: GateStatus::Passed,
            output: String::new(),
            ended: None,
        });
    push(&mut timeline, gate);
    assert!(matches!(timeline.items()[2], TimelineItem::Gate(_)));
}

#[test]
fn edits_are_summed_per_file_for_the_changes_panel() {
    let session = SessionId::new();
    let timeline = Timeline::from_events(
        [
            edit(session, "lib/auth/auth_bloc.dart", 12, 4),
            edit(session, "lib/auth/auth_event.dart", 7, 0),
            command(session, "flutter test", Some(0), "All tests passed!"),
            edit(session, "lib/auth/auth_bloc.dart", 3, 1),
        ]
        .map(Arc::new),
    );

    let changes = timeline.file_changes();
    assert_eq!(changes.len(), 2);
    assert_eq!(changes[0].path, "lib/auth/auth_bloc.dart");
    assert_eq!((changes[0].added, changes[0].removed), (15, 5));
    assert_eq!(changes[0].hunks.len(), 2);
    assert_eq!((changes[1].added, changes[1].removed), (7, 0));
}

#[test]
fn old_items_can_be_dropped_without_losing_later_updates() {
    let session = SessionId::new();
    let mut timeline = Timeline::default();
    for index in 0..10 {
        push(
            &mut timeline,
            event(session, TraceKind::Message, &format!("Step {index} next")),
        );
        push(
            &mut timeline,
            command(session, &format!("step {index}"), Some(0), "ok"),
        );
    }
    push(
        &mut timeline,
        event(session, TraceKind::Message, "Now the tests"),
    );
    let running = command(session, "cargo test", None, "");
    push(&mut timeline, running.clone());

    assert!(timeline.keep_last(4));
    assert!(!timeline.keep_last(4));
    assert_eq!(timeline.len(), 4);
    assert_eq!(
        row(&timeline.items()[1]).label().code.as_deref(),
        Some("step 9")
    );
    assert_eq!(
        push(&mut timeline, running.finished()),
        Some(TimelineChange::Changed { at: 3 })
    );
    assert_eq!(
        push(&mut timeline, event(session, TraceKind::Message, "Done")),
        Some(TimelineChange::Added { at: 4 })
    );
}

#[test]
fn a_card_that_still_waits_for_the_user_is_never_dropped() {
    let session = SessionId::new();
    let mut timeline = Timeline::default();
    let card = event(session, TraceKind::Permission, "Run the deploy").with_payload(
        TracePayload::Permission {
            request_id: "toolu_1".to_owned(),
            tool: "Bash".to_owned(),
            detail: "./deploy.sh".to_owned(),
            asked: None,
            decision: None,
            settled: None,
        },
    );
    push(&mut timeline, event(session, TraceKind::Message, "Step 0"));
    push(&mut timeline, card.clone());
    for index in 1..10 {
        push(
            &mut timeline,
            event(session, TraceKind::Message, &format!("Step {index}")),
        );
    }

    assert!(timeline.keep_last(4));

    assert_eq!(timeline.len(), 5);
    assert_eq!(timeline.trimmed(), 6);
    assert_eq!(timeline.items()[0].key(), card.id);
    assert_eq!(
        timeline.awaiting_user().map(TimelineItem::key),
        Some(card.id)
    );
    assert!(!timeline.keep_last(4));
    assert_eq!(
        push(&mut timeline, card),
        Some(TimelineChange::Changed { at: 0 })
    );
}

struct Watched {
    timeline: Timeline,
    given: Vec<Weak<TraceEvent>>,
}

impl Watched {
    fn hear(&mut self, event: TraceEvent) {
        let event = Arc::new(event);
        self.given.push(Arc::downgrade(&event));
        self.timeline.apply(event);
    }

    fn held(&self) -> usize {
        let held = self.given.iter().filter(|event| event.strong_count() > 0);
        held.count()
    }
}

#[test]
fn a_timeline_is_cut_by_what_it_holds_and_not_by_its_rows() {
    let session = SessionId::new();
    let mut watched = Watched {
        timeline: Timeline::default(),
        given: Vec::new(),
    };
    let mut most = 0;
    for turn in 0..40 {
        watched.hear(event(session, TraceKind::Message, &format!("Turn {turn}")));
        for step in 0..30 {
            watched.hear(command(session, &format!("step {step}"), Some(0), "ok"));
        }
        if watched.timeline.holds_more_than(200) {
            assert!(watched.timeline.keep_events(150));
        }
        most = most.max(watched.held());
    }
    assert_eq!(watched.given.len(), 40 * 31);
    assert!(watched.timeline.len() < 100, "rows alone would not cut it");
    assert!(most <= 200 + 31, "{most} events are held");
    let last = watched.timeline.items().last().unwrap();
    assert_eq!(row(last).events().len(), 30);
}

#[test]
fn a_row_larger_than_the_limit_stays_and_is_not_cut_for_every_step() {
    let session = SessionId::new();
    let mut timeline = Timeline::default();
    push(&mut timeline, event(session, TraceKind::Message, "Begin"));
    let mut cuts = 0;
    for step in 0..50 {
        push(
            &mut timeline,
            command(session, &format!("step {step}"), Some(0), "ok"),
        );
        if timeline.holds_more_than(20) {
            cuts += 1;
            timeline.keep_events(15);
        }
    }
    assert_eq!(timeline.len(), 1);
    assert_eq!(row(&timeline.items()[0]).events().len(), 50);
    assert!(cuts <= 7, "looked {cuts} times");
}

#[test]
fn the_outputs_from_before_can_be_let_go_and_told_again() {
    let session = SessionId::new();
    let mut watched = Watched {
        timeline: Timeline::default(),
        given: Vec::new(),
    };
    for index in 0..60 {
        watched.hear(edit(session, &format!("lib/{index}.dart"), 1, 0));
        watched.hear(event(session, TraceKind::Message, &format!("Note {index}")));
    }
    assert!(watched.timeline.keep_events(20));
    assert_eq!(watched.timeline.file_changes().len(), 60);
    let earlier = watched.held();
    let revision = watched.timeline.outputs_revision();

    watched.timeline.forget_what_was_before();
    assert_eq!(watched.timeline.file_changes().len(), 10);
    assert_eq!(watched.timeline.edited_count(), 60, "the number stays true");
    assert_eq!(earlier - watched.held(), 50);
    assert!(watched.timeline.outputs_revision() > revision);
}
