#![allow(clippy::unwrap_used, clippy::expect_used)]

mod common;

use ade_core::team::Member;
use ade_core::{
    Delivery, EventId, Party, PermissionDecision, Picture, SUBAGENT_WROTE, Standing, TraceKind,
    TracePayload, WordKind,
};
use chrono::TimeDelta;
use serde_json::json;

use common::crew::Crew;
use common::turn::by;

fn member(picture: &Picture, key: EventId) -> &Member {
    picture.member(key).unwrap()
}

fn words(picture: &Picture) -> Vec<(WordKind, Party, Party)> {
    let words = picture.words.iter();
    words
        .map(|word| (word.kind, word.from.clone(), word.to.clone()))
        .collect()
}

#[test]
fn a_launch_makes_a_member_with_its_name_its_task_and_its_role() {
    let mut crew = Crew::asked("Split the work");
    let named = crew.launch(json!({
        "description": "Read calc.py", "subagent_type": "explorer", "name": "parser",
    }));
    let mentioned = crew.launch(json!({ "description": "@docs Write the README" }));
    let plain = crew.launch(json!({ "description": "Add tests" }));
    let team = crew.team();
    assert_eq!(team.goal(), Some("Split the work"));

    let picture = crew.picture();
    let read = |key| {
        let member = member(&picture, key);
        (member.name(), member.task(), member.kind())
    };
    assert_eq!(read(named), (Some("parser"), "Read calc.py", "explorer"));
    assert_eq!(
        read(mentioned),
        (Some("docs"), "Write the README", "general-purpose")
    );
    assert_eq!(read(plain), (None, "Add tests", "general-purpose"));
    assert_eq!(member(&picture, plain).agent_id(), Some("a1"));
    assert_eq!(member(&picture, plain).standing(), Standing::Starts);
}

#[test]
fn a_member_is_at_work_until_it_reports_and_says_what_it_does_now() {
    let mut crew = Crew::asked("Split the work");
    let one = crew.launch(json!({ "description": "Add sub" }));
    crew.reads(Some(one), "lib/a.dart");
    let running = crew.runs(Some(one), "flutter test");
    let picture = crew.picture();
    let working = member(&picture, one);
    assert_eq!(working.standing(), Standing::Works);
    let (label, is_now) = working.doing().unwrap();
    assert!(is_now);
    assert_eq!(
        (label.text.as_str(), label.code.as_deref()),
        ("Running", Some("flutter test"))
    );
    assert_eq!(working.steps(), 2);

    crew.pass(20);
    let mut done = running;
    done.finished_at = Some(crew.now());
    crew.tell(done);
    crew.reports(one, "Added sub.", Some(31_000));
    let picture = crew.picture();
    let done = member(&picture, one);
    assert_eq!(done.standing(), Standing::Done);
    assert_eq!(done.report().unwrap().1, "Added sub.");
    assert_eq!(done.toll().unwrap().tokens, 31_000);
    assert_eq!(done.worked(crew.now()), TimeDelta::seconds(23));
    assert_eq!(picture.tokens(), Some(31_000));
    let rested = picture.at_rest();
    assert!(rested.is_over());
    assert_eq!(rested.took(), TimeDelta::seconds(24), "from the prompt");
}

#[test]
fn a_row_that_closes_after_the_report_does_not_wake_its_agent() {
    let mut crew = Crew::asked("Split the work");
    let one = crew.launch(json!({ "description": "Add sub" }));
    let mut late = crew.runs(Some(one), "make");
    crew.reports(one, "Done.", None);
    crew.pass(1);
    late.finished_at = Some(crew.now());
    crew.tell(late);
    assert_eq!(member(&crew.picture(), one).standing(), Standing::Done);
}

#[test]
fn a_message_that_wakes_an_agent_begins_a_new_round() {
    let mut crew = Crew::asked("Split the work");
    let one = crew.launch(json!({ "description": "Add sub", "name": "maker" }));
    crew.pass(9);
    crew.reports(one, "First", Some(10));
    crew.pass(60);
    crew.writes(None, ("maker", Some(one)), Delivery::Woke);
    let picture = crew.picture();
    let woken = member(&picture, one);
    assert_eq!((woken.rounds(), woken.is_open()), (2, true));
    crew.pass(5);
    assert_eq!(
        member(&crew.picture(), one).worked(crew.now()),
        TimeDelta::seconds(15),
        "the sleep between the rounds is not work"
    );
    crew.reports(one, "Second", Some(20));
    let picture = crew.picture();
    assert_eq!(member(&picture, one).report().unwrap().1, "Second");
    assert_eq!(picture.tokens(), Some(20), "the latest figure, not a sum");
    assert_eq!(
        words(&picture),
        [
            (WordKind::Task, Party::Main, Party::Member(one)),
            (WordKind::Report, Party::Member(one), Party::Main),
            (WordKind::Message, Party::Main, Party::Member(one)),
            (WordKind::Report, Party::Member(one), Party::Main),
        ]
    );
}

#[test]
fn a_letter_finds_its_addressee_by_launch_name_or_agent_id() {
    let mut crew = Crew::asked("Split the work");
    let one = crew.launch_by(
        None,
        "a24a500e1e8ca457c",
        json!({ "description": "Docs", "name": "docs" }),
    );
    let two = crew.launch_by(None, "afc504763327af887", json!({ "description": "Parse" }));
    for (to, member) in [
        ("whatever", Some(one)),
        ("docs", None),
        ("@docs", None),
        ("a24a500e1e8ca457c", None),
    ] {
        crew.writes(Some(two), (to, member), Delivery::Queued);
    }
    let lost = Delivery::lost("No agent named 'qa' is reachable.\nCheck the spelling");
    crew.writes(Some(two), ("qa", None), lost.clone());
    crew.writes(Some(two), ("main", None), Delivery::Arrived);
    let picture = crew.picture();
    let to: Vec<Party> = picture.words[2..]
        .iter()
        .map(|word| word.to.clone())
        .collect();
    let docs = Party::Member(one);
    assert_eq!(
        to,
        [
            docs.clone(),
            docs.clone(),
            docs.clone(),
            docs,
            Party::Stranger("qa".to_owned()),
            Party::Main,
        ]
    );
    assert!(picture.words[6].is_lost());
    assert_eq!(
        lost,
        Delivery::Lost {
            why: "No agent named 'qa' is reachable.".to_owned()
        }
    );
}

#[test]
fn a_message_stored_as_a_plain_tool_row_is_read_too() {
    let mut crew = Crew::asked("Split the work");
    let one = crew.launch_by(None, "a24a500e1e8ca457c", json!({ "description": "Docs" }));
    let row = |input, output: serde_json::Value| TracePayload::Tool {
        tool: "SendMessage".to_owned(),
        input,
        output: Some(output.to_string()),
        status: ade_core::ToolStatus::Completed,
    };
    let old = crew
        .turn
        .event(TraceKind::ToolCall, "Writing to an agent")
        .with_payload(row(
            json!({ "to": "a24a500e1e8ca457c", "message": "Thanks.\nAdd a line." }),
            json!({ "success": true, "resumedAgentId": "a24a500e1e8ca457c" }),
        ));
    crew.reports(one, "Read it.", None);
    crew.pass(3);
    let old = old.with_timestamps(crew.now(), Some(crew.now()));
    crew.tell(old);
    let picture = crew.picture();
    let word = picture.words.last().unwrap();
    assert_eq!(word.to, Party::Member(one));
    assert_eq!(
        (word.line(), word.text()),
        ("Thanks.", "Thanks.\nAdd a line.")
    );
    assert!(member(&picture, one).is_open());
}

#[test]
fn words_of_a_subagent_to_the_main_agent_are_a_message_and_not_its_end() {
    let mut crew = Crew::asked("Split the work");
    let one = crew.launch(json!({ "description": "Add sub" }));
    let half = crew
        .turn
        .event(TraceKind::Subagent, SUBAGENT_WROTE)
        .with_payload(TracePayload::Text {
            text: "Half way there.".to_owned(),
        });
    crew.tell(by(one, half));
    let picture = crew.picture();
    assert!(member(&picture, one).is_open());
    let word = picture.words.last().unwrap();
    assert_eq!((word.kind, &word.to), (WordKind::Message, &Party::Main));
    assert_eq!(word.line(), "Half way there.");
}

#[test]
fn a_member_that_asks_waits_for_you_and_a_no_is_counted() {
    let mut crew = Crew::asked("Split the work");
    let one = crew.launch(json!({ "description": "Add sub" }));
    let card = crew.asks(one, None);
    let picture = crew.picture();
    assert_eq!(member(&picture, one).standing(), Standing::AsksYou);
    assert_eq!(member(&picture, one).asks()[0].id, card.id);
    assert_eq!(picture.words.last().unwrap().to, Party::You);

    crew.pass(4);
    let denied = crew.asks(one, Some(PermissionDecision::Deny));
    let answered = card
        .with_payload(denied.payload.clone())
        .with_timestamps(denied.started_at, Some(crew.now()));
    crew.told.retain(|event| event.id != denied.id);
    crew.tell(answered);
    let picture = crew.picture();
    assert_eq!(member(&picture, one).standing(), Standing::Starts);
    assert_eq!(member(&picture, one).denied(), 1);
}

#[test]
fn whoever_launched_others_waits_for_them_and_not_while_it_works() {
    let mut crew = Crew::asked("Split the work");
    let lead = crew.launch(json!({ "description": "Lead the port" }));
    let inner = crew.launch_by(
        Some(lead),
        "a2",
        json!({ "description": "Port the parser" }),
    );
    let own = crew.reads(Some(lead), "a.rs");
    let picture = crew.picture();
    assert_eq!(member(&picture, lead).standing(), Standing::Works);
    assert_eq!(member(&picture, inner).launched_by(), Some(lead));
    assert_eq!((picture.depth(lead), picture.depth(inner)), (1, 2));

    crew.pass(5);
    let picture = crew.picture();
    assert_eq!(member(&picture, lead).waits_for(), [inner]);
    assert_eq!(picture.main.waits_for(), [lead]);
    assert_eq!(picture.main.standing(), Standing::Waits);
    assert_eq!(member(&picture, lead).latest().unwrap().id, own);

    crew.reports(inner, "Ported.", None);
    let picture = crew.picture();
    assert_eq!(picture.words.last().unwrap().to, Party::Member(lead));
    assert!(member(&picture, lead).waits_for().is_empty());
}

#[test]
fn an_agent_the_turn_waits_for_comes_back_with_its_launch() {
    let mut crew = Crew::asked("Look around");
    let launch = crew.waited_for("Look around");
    let picture = crew.picture();
    assert_eq!(picture.main.waits_for(), [launch.id]);
    crew.reads(Some(launch.id), "a.rs");
    crew.pass(3);
    crew.comes_back(&launch, "Nothing odd.");
    let picture = crew.picture();
    assert_eq!(member(&picture, launch.id).standing(), Standing::Done);
    assert_eq!(
        member(&picture, launch.id).report().unwrap().1,
        "Nothing odd."
    );
    assert_eq!(picture.words.last().unwrap().kind, WordKind::Report);
}

#[test]
fn a_failure_is_told_with_its_reason() {
    let mut crew = Crew::asked("Split the work");
    let one = crew.launch(json!({ "description": "Add sub" }));
    let two = crew.launch(json!({ "description": "Add tests" }));
    let cut = crew.turn.event(TraceKind::Error, "Server overloaded");
    crew.tell(by(one, cut));
    let summary = r#"Agent "Add tests" failed: no network"#;
    crew.reports_as(two, summary, "Could not start.", None);
    let picture = crew.picture();
    for (key, why) in [(one, "Server overloaded"), (two, "Could not start.")] {
        let failed = member(&picture, key);
        assert_eq!(
            (failed.standing(), failed.fault()),
            (Standing::Failed, Some(why))
        );
    }
}

#[test]
fn a_file_two_agents_edited_is_shared_and_names_both() {
    let mut crew = Crew::asked("Split the work");
    let one = crew.launch(json!({ "description": "Add sub" }));
    let two = crew.launch(json!({ "description": "Add tests" }));
    crew.edits(Some(one), "lib/a.dart");
    crew.edits(Some(one), "lib/b.dart");
    crew.edits(Some(two), "lib/a.dart");
    crew.edits(None, "lib/c.dart");
    let picture = crew.picture();
    let shared: Vec<_> = picture.shared_files().collect();
    assert_eq!(shared.len(), 1);
    assert_eq!(shared[0].path, "lib/a.dart");
    assert_eq!(shared[0].by, [Some(one), Some(two)]);
    assert_eq!((shared[0].added, shared[0].removed), (6, 2));
    assert_eq!(picture.files_of(None).count(), 1);
}
