use std::collections::HashMap;
use std::time::Duration;

use ade_core::team::{SpanKind, What};
use ade_core::{Delivery, Party, Reel, Standing, Store, Teams, TraceKind, TracePayload, WordKind};
use ade_words::{Tongue, said_in};
use chrono::TimeDelta;
use serde_json::json;

use crate::common::crew::Crew;
use crate::common::turn::by;

fn worked_together() -> Crew {
    let mut crew = Crew::asked("Port the parser");
    let one = crew.launch_by(
        None,
        "a0000000000000001",
        json!({ "description": "Port the parser", "name": "parser" }),
    );
    let two = crew.launch_by(
        None,
        "a0000000000000002",
        json!({ "description": "Write the docs", "name": "docs" }),
    );
    crew.edits(Some(one), "src/parser.rs");
    crew.writes(Some(one), ("docs", Some(two)), Delivery::Queued);
    crew.reads(Some(two), "README.md");
    crew.pass(400);
    crew.reports(one, "Ported.", Some(41_000));
    crew.edits(Some(two), "README.md");
    crew.reports(two, "Documented.", Some(23_000));
    crew
}

#[test]
fn a_team_read_from_the_store_is_the_team_that_was_seen() {
    let crew = worked_together();
    let store = Store::open_in_memory().unwrap();
    for event in &crew.told {
        store.upsert_trace_event(event).unwrap();
    }
    let kept = store.trace_events(crew.turn.session).unwrap();
    assert!(kept.iter().all(|event| event.agent_id.is_none()));
    let kept = Teams::from_events(&kept);
    let at = crew.now();
    let (seen, read) = (crew.team(), kept.latest().unwrap().clone());
    assert_eq!(seen.goal(), read.goal());
    assert_eq!(seen.picture(at), read.picture(at));
    let ids: Vec<_> = read.picture(at).members.to_vec();
    assert_eq!(ids[1].agent_id(), Some("a0000000000000002"));
}

#[test]
fn a_story_told_out_of_order_gives_the_same_picture() {
    let crew = worked_together();
    let mut told = crew.told.clone();
    let last = told.len() - 1;
    told.swap(3, 4);
    told.swap(last - 1, last);
    let jumbled = Teams::from_events(&told);
    assert_eq!(
        jumbled.latest().unwrap().picture(crew.now()),
        crew.picture()
    );
}

#[test]
fn the_next_task_gets_a_team_of_its_own_and_a_call_brings_the_old_one_back() {
    let mut crew = worked_together();
    let old = crew.picture().members[0].key().unwrap();
    crew.reads(None, "src/lib.rs");
    assert_eq!(crew.teams().all().len(), 1, "the main agent goes on alone");

    crew.prompt("Now the tests");
    crew.reads(None, "tests/a.rs");
    assert_eq!(crew.picture().words.len(), 5, "a new turn is not its work");
    let fresh = crew.launch(json!({ "description": "Add tests" }));
    let teams = crew.teams();
    assert_eq!(teams.all().len(), 2);
    assert_eq!(teams.latest().unwrap().goal(), Some("Now the tests"));
    assert_eq!(crew.picture().members[0].key(), Some(fresh));

    crew.reports(fresh, "Added.", None);
    crew.prompt("One more thing for the parser");
    crew.writes(None, ("parser", Some(old)), Delivery::Woke);
    let picture = crew.picture();
    assert_eq!(picture.member(old).unwrap().rounds(), 2);
    assert_eq!(crew.teams().all().len(), 2);
}

#[test]
fn a_question_in_between_does_not_split_a_team_at_work() {
    let mut crew = Crew::asked("Split the work");
    crew.launch(json!({ "description": "Add sub" }));
    crew.pass(30);
    crew.prompt("How is it going?");
    crew.launch(json!({ "description": "Add tests" }));
    assert_eq!(crew.teams().all().len(), 1);
    assert_eq!(crew.picture().members.len(), 2);

    crew.pass(3_600);
    crew.prompt("Something else");
    crew.launch(json!({ "description": "Write the docs" }));
    assert_eq!(crew.teams().all().len(), 2, "nobody was heard for an hour");
}

#[test]
fn whoever_never_reported_has_left_when_the_session_rests() {
    let mut crew = Crew::asked("Split the work");
    let one = crew.launch(json!({ "description": "Add sub" }));
    crew.reads(Some(one), "a.rs");
    let mut teams = crew.teams();
    let heard = crew.now();
    crew.pass(50);
    assert!(teams.let_go(crew.now()));
    let picture = teams.latest().unwrap().picture(crew.now());
    let left = picture.member(one).unwrap();
    assert_eq!(
        (left.standing(), left.ended()),
        (Standing::Left, Some(heard))
    );

    crew.pass(5);
    crew.reads(Some(one), "b.rs");
    teams.hear(crew.told.last().unwrap());
    let picture = teams.latest().unwrap().picture(crew.now());
    assert!(picture.member(one).unwrap().is_open(), "it was only quiet");
}

#[test]
fn an_older_copy_from_the_store_does_not_undo_what_was_seen() {
    let mut crew = Crew::asked("Split the work");
    let one = crew.launch(json!({ "description": "Add sub" }));
    let running = crew.runs(Some(one), "make");
    let mut done = running.clone();
    crew.pass(4);
    done.finished_at = Some(crew.now());
    crew.tell(done);
    let mut teams = crew.teams();
    for event in &crew.told {
        teams.hear(event);
    }
    assert!(!teams.hear(&running), "the store was a step behind");
    assert_eq!(teams.latest().unwrap(), &crew.team());
    crew.launch(json!({ "description": "Add tests" }));
    teams.hear(crew.told.last().unwrap());
    assert_eq!(
        teams.all().len(),
        1,
        "the prompt that was read twice parts nobody"
    );
}

#[test]
fn a_member_knows_when_it_worked_when_it_asked_and_when_it_slept() {
    let mut crew = Crew::asked("Split the work");
    let one = crew.launch(json!({ "description": "Add sub", "name": "maker" }));
    let began = crew.now();
    let card = crew.asks(one, None);
    crew.pass(10);
    let answered = card.settled().with_timestamps(began, Some(crew.now()));
    let (asked, given) = (began, crew.now());
    crew.tell(answered);
    crew.pass(5);
    crew.reports(one, "First", None);
    let slept = crew.now();
    crew.pass(30);
    crew.writes(None, ("maker", Some(one)), Delivery::Woke);
    let woke = crew.now();
    let spans: Vec<_> = crew.picture().members[0]
        .spans()
        .iter()
        .map(|span| (span.kind, span.from, span.until))
        .collect();
    use SpanKind::{Asks, Work};
    assert_eq!(
        spans,
        [
            (Work, began, Some(asked)),
            (Asks, asked, Some(given)),
            (Work, given, Some(slept)),
            (Work, woke, None),
        ]
    );
    let rested = crew.picture().at_rest();
    assert_eq!(rested.members[0].standing(), Standing::Left);
    assert_eq!(rested.main.standing(), Standing::Done);
}

#[test]
fn steps_under_a_made_up_id_go_to_the_launch_the_report_names() {
    let mut crew = Crew::asked("Look around");
    let launch = crew.waited_for("Look around");
    let unknown = ade_core::EventId::new();
    crew.reads(Some(unknown), "a.rs");
    assert_eq!(crew.picture().members.len(), 1, "nobody is there twice");
    let report = crew
        .turn
        .event(TraceKind::Subagent, "Subagent reported back")
        .with_payload(TracePayload::Report {
            agent: Some("a7".to_owned()),
            text: "Nothing odd.".to_owned(),
            under: Some(unknown),
            toll: None,
        });
    crew.tell(by(launch.id, report));
    crew.comes_back(&launch, "Nothing odd.");
    let picture = crew.picture();
    assert_eq!(picture.members.len(), 1);
    assert_eq!(picture.members[0].steps(), 1);
    assert_eq!(picture.members[0].agent_id(), Some("a7"));
    let reports = picture.words.iter();
    let reports = reports.filter(|word| word.kind == WordKind::Report);
    assert_eq!(reports.count(), 1);
}

#[test]
fn a_replay_is_short_keeps_the_order_and_cuts_the_silence() {
    let crew = worked_together();
    let team = crew.team();
    let reel = Reel::of(&team);
    let length = reel.length();
    assert!(length >= Duration::from_secs(4) && length <= Duration::from_secs(15));

    let kinds: Vec<WordKind> = reel.stops().iter().map(|stop| stop.kind).collect();
    assert_eq!(
        kinds,
        [
            WordKind::Task,
            WordKind::Task,
            WordKind::Message,
            WordKind::Report,
            WordKind::Report,
        ]
    );
    assert!(reel.stops().is_sorted_by_key(|stop| stop.film));
    for (seen, stop) in reel.stops().iter().enumerate() {
        let picture = reel.picture(stop.film).unwrap();
        assert_eq!(
            picture.words.len(),
            seen + 1,
            "{:?} is told at its stop",
            stop.kind
        );
        assert_eq!(reel.time_at(stop.film), Some(stop.at));
    }
    let silence = reel.stops()[3].film - reel.stops()[2].film;
    assert!(silence < length / 2, "400 s of silence take {silence:?}");
    assert_eq!(reel.picture(length), Some(team.picture(crew.now())));
}

#[test]
fn a_replay_can_be_walked_stop_by_stop() {
    let reel = Reel::of(&worked_together().team());
    let mut film = Duration::ZERO;
    let mut walked = 0;
    while let Some(next) = reel.next_stop(film) {
        assert!(next > film);
        assert_eq!(
            reel.stop_before(next + Duration::from_millis(1)),
            Some(next)
        );
        film = next;
        walked += 1;
    }
    assert_eq!(walked, reel.stops().len());
    let before = reel.stops()[2].at - TimeDelta::milliseconds(300);
    assert!(reel.film_at(before) < reel.stops()[2].film);
    assert_eq!(reel.stops()[2].to, reel.stops()[1].to);
    let empty = Reel::default();
    assert_eq!(
        (empty.length(), empty.picture(film)),
        (Duration::ZERO, None)
    );
}

#[test]
fn a_long_team_forgets_its_oldest_steps_and_never_a_word() {
    let mut crew = Crew::asked("Read everything");
    let one = crew.launch(json!({ "description": "Read everything" }));
    for at in 0..3_100 {
        crew.reads(Some(one), &format!("src/{at}.rs"));
    }
    crew.reports(one, "Read.", None);
    let team = crew.team();
    let opened = team.moments().into_iter();
    let words = opened.filter(|moment| !matches!(moment.entry.what, What::Step(_)));
    assert_eq!(words.count(), 2);
    let picture = team.picture(crew.now());
    assert_eq!(picture.words.len(), 2);
    assert_eq!(picture.words[1].to, Party::Main);
}

#[test]
fn an_agent_the_turn_waits_for_is_told_apart_by_its_first_step() {
    let mut crew = Crew::asked("Look at both");
    let launch = crew.waited_for("Read the server");
    let unknown = crew.picture();
    assert_eq!(unknown.members[0].agent_id(), None);
    let mut step = by(launch.id, crew.turn.read("a.rs"));
    step.agent_id = Some("a-server".to_owned());
    crew.tell(step);
    assert_eq!(crew.picture().members[0].agent_id(), Some("a-server"));
}

#[test]
fn a_team_is_over_when_whoever_leads_it_is_done_too() {
    let mut crew = Crew::asked("Split the work");
    let one = crew.launch(json!({ "description": "Add sub" }));
    crew.reports(one, "Added sub.", None);
    crew.pass(4);
    crew.reads(None, "a.rs");
    let at_work = crew.picture();
    assert!(!at_work.is_over(), "the main agent still reads the result");
    assert_eq!(at_work.ended(), None);
    let rested = crew.picture().at_rest();
    assert!(rested.is_over());

    crew.pass(60);
    crew.prompt("Now something else");
    crew.reads(None, "b.rs");
    let left = crew.picture();
    assert!(left.is_over(), "the person went on to another thing");
    assert_eq!(left.main.steps(), rested.main.steps());
    assert_eq!(left.took(), rested.took());
}

fn steps_done(teams: &Teams) -> Vec<String> {
    let moments = teams.latest().unwrap().moments().into_iter();
    let done = moments.filter_map(|moment| match &moment.entry.what {
        What::Step(step) => Some(step.done.text.clone()),
        _ => None,
    });
    done.collect()
}

#[test]
fn the_steps_of_a_team_are_told_anew_in_another_tongue() {
    let mut crew = Crew::asked("Port the parser");
    let one = crew.launch(json!({ "description": "Port the parser" }));
    let forgotten = crew.reads(Some(one), "README.md");
    crew.edits(Some(one), "src/parser.rs");
    let mut teams = crew.teams();
    let english = steps_done(&teams);
    let known = crew.told.iter().filter(|event| event.id != forgotten);
    let told: HashMap<_, _> = known.map(|event| (event.id, event)).collect();

    said_in(Tongue::Russian, || teams.says_it_anew(&told));

    let russian = steps_done(&teams);
    assert_eq!(russian.len(), english.len());
    assert_eq!(russian.first(), english.first(), "it is not in the chat");
    assert_ne!(russian.last(), english.last());
    teams.says_it_anew(&told);
    assert_eq!(steps_done(&teams), english);
}
