use super::*;

fn task(id: &str, kind: &str) -> BackgroundTask {
    BackgroundTask {
        id: id.to_owned(),
        kind: kind.to_owned(),
        status: "running".to_owned(),
        agent_type: "Explore".to_owned(),
    }
}

#[test]
fn the_list_of_a_stop_is_the_truth_about_who_works() {
    let mut crew = Crew::default();
    for id in ["a", "b", "c"] {
        crew.meet(id, Some("Explore"));
        crew.works(id);
    }
    let asking = [Agent::Sub("c".to_owned())];
    let vanished = crew.listed(&[task("a", SUBAGENT), task("sh", "shell")], &asking);
    assert_eq!(vanished, [Agent::Sub("b".to_owned())]);
    assert_eq!(
        crew.line().as_ref().map(Line::text),
        Some("2 agents at work")
    );
    assert!(!crew.knows("sh"));
    crew.listed(&[task("w", WORKFLOW)], &[]);
    assert_eq!(
        crew.line().as_ref().map(Line::text),
        Some("Workflow working")
    );
    crew.listed(&[], &[]);
    assert_eq!(crew.line(), None);
}

#[test]
fn a_teammate_nobody_hears_does_not_keep_the_session_at_work_for_ever() {
    let mut crew = Crew::default();
    let team = [task("t", TEAMMATE), task("s", SUBAGENT)];
    crew.listed(&team, &[]);
    assert_eq!(
        crew.line().as_ref().map(Line::text),
        Some("2 agents at work")
    );

    let later = Instant::now() + TEAMMATE_AWAY;
    crew.listed_at(later, &team, &[]);
    assert_eq!(
        crew.line().as_ref().map(Line::text),
        Some("1 agent at work")
    );

    crew.member("t").heard = later;
    crew.listed_at(later, &team, &[]);
    assert_eq!(
        crew.line().as_ref().map(Line::text),
        Some("2 agents at work")
    );
}

#[test]
fn a_subagent_that_sends_nothing_for_long_is_named() {
    let mut crew = Crew::default();
    crew.meet("a", Some("implementer"));
    crew.works("a");
    assert!(crew.silent(Instant::now()).is_empty());
    let later = Instant::now() + SILENT_FOR;
    let named = ("a".to_owned(), "implementer".to_owned(), 5);
    assert_eq!(crew.silent(later), [named]);
    crew.left("a");
    assert!(crew.silent(later).is_empty());
}

#[test]
fn an_interrupt_takes_only_those_the_turn_was_waiting_for() {
    let mut crew = Crew::default();
    crew.meet("waited", Some("Explore"));
    crew.works("waited");
    crew.meet("apart", Some("Explore"));
    crew.launched("apart", EventId::new(), true);
    assert_eq!(crew.turn_interrupted(), [Agent::Sub("waited".to_owned())]);
    assert_eq!(
        crew.line().as_ref().map(Line::text),
        Some("1 agent at work")
    );
}

#[test]
fn a_subagent_is_tied_to_a_launch_only_when_it_can_be_no_other() {
    let mut crew = Crew::default();
    let (first, second) = (EventId::new(), EventId::new());
    for id in ["a", "b"] {
        crew.meet(id, Some("Explore"));
    }
    crew.launched_by_one_of("a", &[first, second]);
    let own = crew.signature("a").1;
    assert!(own != Some(first) && own != Some(second));
    crew.launched_by_one_of("a", &[first]);
    assert_eq!(crew.signature("a"), ("Explore", Some(first)));
    crew.launched_by_one_of("b", &[first, second]);
    assert_eq!(crew.signature("b"), ("Explore", Some(second)));
}

#[test]
fn those_who_left_long_ago_are_forgotten_and_whoever_works_is_not() {
    let mut crew = Crew::default();
    crew.meet("works", Some("Explore"));
    crew.works("works");
    let mut most = 0;
    for number in 0..5_000 {
        crew.meet(&format!("a{number}"), Some("Explore"));
        crew.forget_the_oldest();
        most = most.max(crew.members.len());
    }
    assert!(most <= MOST_KNOWN * 5 / 4, "{most} are known");
    assert!(crew.is_on_duty("works"));
    assert!(crew.knows("a4999") && !crew.knows("a0"));
}

#[test]
fn a_helper_of_claude_code_itself_is_not_counted() {
    let mut crew = Crew::default();
    crew.meet("own", Some(""));
    crew.works("own");
    assert_eq!(crew.line(), None);
    assert!(!crew.left("own"));
    assert_eq!(crew.signature("own").0, SUBAGENT);
}

#[test]
fn one_who_comes_back_stands_under_its_launch_unless_this_life_met_it() {
    let mut crew = Crew::default();
    let (before, now) = (EventId::new(), EventId::new());
    assert!(crew.came_back("a", before, "Explore"));
    assert_eq!(crew.signature("a"), ("Explore", Some(before)));
    assert!(!crew.is_on_duty("a"));
    assert!(crew.came_back("anybody", before, SUBAGENT));
    assert!(
        !crew.has_a_kind("anybody"),
        "the word for anybody is no kind"
    );

    crew.meet("b", None);
    let made_up = crew.signature("b").1;
    assert!(!crew.came_back("b", before, "Explore"));
    assert_eq!(crew.signature("b").1, made_up, "it stays where it works");
    assert!(!crew.has_a_kind("b"));

    crew.launched("c", now, false);
    assert!(!crew.came_back("c", before, "Explore"));
    assert_eq!(crew.signature("c").1, Some(now));
}
