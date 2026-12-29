use std::sync::Arc;

use ade_core::{
    AgentStatus, BusEvent, DiffStat, Ended, GateStatus, ProvenCheck, SessionId, TaskSession,
    ToolStatus, TraceKind, TracePayload, time,
};
use chrono::TimeDelta;
use gpui_kit::base::test_support::texts;
use gpui_kit::{ElementId, TestAppContext};

use super::stands::asked_for;
use super::{Desk, RESTED, asks, desk, edited, told};
use crate::cockpit::HomeKey;
use crate::evidence::tests::proof;
use crate::{ids, signal};

fn a_second_later() {
    time::hold(time::now() + TimeDelta::seconds(1));
}

fn proven(session: &TaskSession, has_passed: bool) -> BusEvent {
    let mut proof = proof("src/total.rs", true, false);
    proof.session_id = session.id;
    if !has_passed {
        proof.checks[0].passed = false;
        proof.checks[0].ended = Some(Ended::Failed);
    }
    BusEvent::Proof(Arc::new(proof))
}

fn read(session: &TaskSession) -> BusEvent {
    let payload = TracePayload::Tool {
        tool: "Read".to_owned(),
        input: serde_json::json!({ "file_path": "README.md" }),
        output: Some(String::new()),
        status: ToolStatus::Completed,
    };
    asks(session, TraceKind::ToolCall, payload)
}

#[gpui_kit::test]
fn a_row_the_headline_and_the_sidebar_say_what_the_checks_said(cx: &mut TestAppContext) {
    let mut desk = desk(cx);
    let mut done = desk.session("Widget timeline", AgentStatus::ReadyForReview);
    done.diff = DiffStat {
        added: 46,
        removed: 9,
        files: 2,
    };
    let title = done.title.clone();
    desk.hears(vec![
        told(&done),
        asked_for(&done, "Refresh it"),
        edited(&done),
        proven(&done, true),
    ]);
    desk.pass(RESTED);
    assert_eq!(desk.row_words(done.id), "Widget timeline|Tests passed");
    assert_eq!(
        desk.sentence(),
        "Nothing needs you. Widget timeline is ready."
    );

    a_second_later();
    desk.hears(vec![asked_for(&done, "What is in it?"), read(&done)]);
    desk.pass(RESTED);
    assert_eq!(
        desk.row_words(done.id),
        "Widget timeline|Tests passed",
        "a question changes nothing"
    );

    a_second_later();
    desk.hears(vec![asked_for(&done, "Round it"), edited(&done)]);
    desk.pass(RESTED);
    assert_eq!(desk.row_words(done.id), "Widget timeline|Not checked");

    desk.hears(vec![proven(&done, false)]);
    desk.pass(RESTED);
    assert_eq!(desk.sections(), [(HomeKey::NeedsYou, title, true)]);
    assert_eq!(desk.sentence(), "One needs you.");
    let cockpit = desk
        .shell
        .read_with(desk.cx, |shell, _| shell.cockpit().clone());
    cockpit.read_with(desk.cx, |cockpit, _| {
        assert_eq!(cockpit.state().section_of(&done), HomeKey::NeedsYou);
    });
}

fn ran(session: &TaskSession, command: &str) -> BusEvent {
    let payload = TracePayload::Command {
        command: command.to_owned(),
        exit_code: Some(0),
        output: String::new(),
    };
    asks(session, TraceKind::Command, payload)
}

fn checked(session: &TaskSession, output: &str) -> BusEvent {
    let payload = TracePayload::Gate {
        check: "tests".to_owned(),
        command: "flutter test".to_owned(),
        status: GateStatus::Passed,
        output: output.to_owned(),
        ended: Some(Ended::Passed),
    };
    asks(session, TraceKind::GateCheck, payload)
}

struct Said {
    home: String,
    row: Option<String>,
    bar: String,
    changes: Option<String>,
}

impl Desk<'_> {
    fn says_of(&mut self, id: SessionId) -> Said {
        let cockpit = self
            .shell
            .read_with(self.cx, |shell, _| shell.cockpit().clone());
        cockpit.update(self.cx, |cockpit, cx| cockpit.show_home(cx));
        self.pass(RESTED);
        let home = self.row_words(id);
        cockpit.update(self.cx, |cockpit, cx| cockpit.open_session(id, cx));
        self.pass(RESTED);
        let bar = self.cx.update(|window, _| {
            let drawn = texts(window).into_iter();
            let own = drawn.filter(|text| text.path().contains(&ElementId::from(ids::BAR_CHECKS)));
            let own: Vec<String> = own.map(|text| text.text().to_string()).collect();
            own.join(" ")
        });
        let (row, changes) = cockpit.read_with(self.cx, |cockpit, _| {
            let session = cockpit.state().session(id).unwrap();
            let line = signal::of(session, cockpit, time::now());
            let evidence = cockpit.evidence_of(session);
            (line.said(), evidence.map(|evidence| evidence.line))
        });
        Said {
            home,
            row,
            bar,
            changes,
        }
    }

    fn a_person_saves(&mut self, file: &str) {
        a_second_later();
        let file = self.project.root.join(file);
        let cockpit = self
            .shell
            .read_with(self.cx, |shell, _| shell.cockpit().clone());
        cockpit.update(self.cx, |cockpit, cx| cockpit.a_person_saved(&[file], cx));
        self.pass(1);
    }
}

fn green(desk: &mut Desk<'_>, title: &str) -> TaskSession {
    let mut done = desk.session(title, AgentStatus::ReadyForReview);
    done.gate_status = GateStatus::Passed;
    done.diff = DiffStat {
        added: 46,
        removed: 9,
        files: 2,
    };
    desk.hears(vec![
        told(&done),
        asked_for(&done, "Refresh it"),
        edited(&done),
        checked(&done, ""),
        proven(&done, true),
    ]);
    done
}

#[gpui_kit::test]
fn a_pass_is_over_everywhere_when_a_person_edits_a_file(cx: &mut TestAppContext) {
    let mut desk = desk(cx);
    let done = green(&mut desk, "Widget timeline");
    let said = desk.says_of(done.id);
    assert_eq!(said.home, "Widget timeline|Tests passed");
    assert_eq!(said.row.as_deref(), Some("Ready, tests passed"));
    assert_eq!(said.bar, "Tests passed");
    assert!(said.changes.unwrap().starts_with("Tests passed."));

    desk.a_person_saves("lib/total.dart");
    let said = desk.says_of(done.id);
    assert_eq!(said.home, "Widget timeline|Not checked");
    assert_eq!(said.row.as_deref(), Some("Finished, not checked"));
    assert_eq!(said.bar, "Not checked");
    assert!(said.changes.unwrap().starts_with("Not checked since"));
}

#[gpui_kit::test]
fn a_question_between_the_checks_and_the_edit_hides_nothing(cx: &mut TestAppContext) {
    let mut desk = desk(cx);
    let read_only = green(&mut desk, "Widget timeline");
    let looked = green(&mut desk, "Rate limits");
    let again = ProvenCheck::not_run_again("tests");
    a_second_later();
    desk.hears(vec![
        asked_for(&read_only, "What is in it?"),
        read(&read_only),
        checked(&read_only, &again),
        asked_for(&looked, "Who wrote it?"),
        ran(&looked, "git log -1"),
        checked(&looked, &again),
    ]);
    for (session, title) in [(&read_only, "Widget timeline"), (&looked, "Rate limits")] {
        let said = desk.says_of(session.id);
        assert_eq!(said.home, format!("{title}|Tests passed"));
        assert_eq!(said.row.as_deref(), Some("Ready, tests passed"), "{title}");
        assert!(said.bar.ends_with("passed"), "{title}: {}", said.bar);
    }

    desk.a_person_saves("lib/total.dart");
    for (session, title) in [(&read_only, "Widget timeline"), (&looked, "Rate limits")] {
        let said = desk.says_of(session.id);
        assert_eq!(said.home, format!("{title}|Not checked"));
        assert_eq!(said.row.as_deref(), Some("Finished, not checked"));
        assert_eq!(said.bar, "Not checked", "{title}");
        let changes = said.changes.unwrap_or_default();
        assert!(!changes.contains("Nothing changed since"), "{changes}");
    }
}

#[gpui_kit::test]
fn checks_that_passed_a_moment_ago_wait_for_no_proof(cx: &mut TestAppContext) {
    let mut desk = desk(cx);
    let done = green(&mut desk, "Widget timeline");
    desk.a_person_saves("lib/total.dart");
    a_second_later();
    desk.hears(vec![
        asked_for(&done, "Round it"),
        edited(&done),
        checked(&done, ""),
    ]);
    let said = desk.says_of(done.id);
    assert_eq!(said.row.as_deref(), Some("Ready, tests passed"));
    assert_eq!(said.home, "Widget timeline|Tests passed");
}

#[gpui_kit::test]
fn a_command_that_only_reads_leaves_what_the_agent_tested(cx: &mut TestAppContext) {
    let mut desk = desk(cx);
    let mut done = desk.session("Widget timeline", AgentStatus::ReadyForReview);
    done.diff = DiffStat {
        added: 46,
        removed: 9,
        files: 2,
    };
    desk.hears(vec![
        told(&done),
        asked_for(&done, "Refresh it"),
        edited(&done),
        proven(&done, true),
        asked_for(&done, "What is here?"),
        ran(&done, "ls -la"),
    ]);
    let said = desk.says_of(done.id);
    assert_eq!(said.home, "Widget timeline|Tests passed");
    assert_eq!(said.row.as_deref(), Some("Ready, tests passed"));
    assert_eq!(said.bar, "Tests passed");
    assert!(said.changes.unwrap().starts_with("Tests passed."));

    a_second_later();
    desk.hears(vec![asked_for(&done, "Tidy it"), ran(&done, "./tidy.sh")]);
    let said = desk.says_of(done.id);
    assert_eq!(said.home, "Widget timeline|Not checked");
    assert_eq!(said.row.as_deref(), Some("Finished, not checked"));
}

#[gpui_kit::test]
fn what_a_person_saved_while_the_checks_ran_is_not_checked(cx: &mut TestAppContext) {
    let mut desk = desk(cx);
    let done = green(&mut desk, "Widget timeline");
    a_second_later();
    desk.hears(vec![
        asked_for(&done, "Round it"),
        edited(&done),
        checked(&done, ""),
    ]);
    let comes_later = proven(&done, true);
    desk.a_person_saves("lib/total.dart");
    let said = desk.says_of(done.id);
    assert_eq!(said.row.as_deref(), Some("Finished, not checked"));

    desk.hears(vec![comes_later]);
    let said = desk.says_of(done.id);
    assert_eq!(said.home, "Widget timeline|Not checked");
    assert_eq!(said.row.as_deref(), Some("Finished, not checked"));
    assert_eq!(said.bar, "Not checked");
}
