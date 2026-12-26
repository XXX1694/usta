use ade_core::broke::{Answer, Hand, Next, Search, Verdict, told_by, turns_between};
use ade_core::{Checkpoint, Moment};
use chrono::{DateTime, TimeDelta, Utc};

struct Went {
    verdict: Verdict,
    runs: usize,
    states: Vec<usize>,
}

fn seek(mut search: Search, mut check: impl FnMut(usize) -> Answer) -> Went {
    let mut states = Vec::new();
    loop {
        match search.step() {
            Next::Run(at) => {
                assert!(search.runs() < 60, "it goes on for ever");
                if !states.contains(&at) {
                    states.push(at);
                }
                search.hears(at, check(at));
            }
            Next::Over(verdict) => {
                return Went {
                    verdict,
                    runs: search.runs(),
                    states,
                };
            }
        }
    }
}

fn red_from(first: usize) -> impl FnMut(usize) -> Answer {
    move |at| match at < first {
        true => Answer::Passed,
        false => Answer::Failed,
    }
}

#[test]
fn of_sixteen_turns_the_one_that_broke_it_is_found_in_five_places() {
    for culprit in 1..=16 {
        let search = Search::among(17);
        let most = search.about_runs();
        let went = seek(search, red_from(culprit));
        let wanted = Verdict::Broke {
            good: culprit - 1,
            bad: culprit,
        };
        assert_eq!(went.verdict, wanted);
        assert!(went.states.len() <= 5, "{culprit}: {:?}", went.states);
        assert!(went.runs <= most, "{} of {most}", went.runs);
        assert!(most <= 13, "{most}");
    }
}

#[test]
fn every_length_ends_and_names_the_right_turn() {
    for states in 2..=60 {
        for culprit in 1..states {
            let went = seek(Search::among(states), red_from(culprit));
            let wanted = Verdict::Broke {
                good: culprit - 1,
                bad: culprit,
            };
            assert_eq!(went.verdict, wanted, "{culprit} of {states}");
        }
    }
}

fn told(states: usize, green: &[usize], red: &[usize]) -> Vec<Option<bool>> {
    let mut told = vec![None; states];
    green.iter().for_each(|at| told[*at] = Some(true));
    red.iter().for_each(|at| told[*at] = Some(false));
    told
}

#[test]
fn what_was_seen_in_the_talk_makes_the_way_shorter_and_is_still_checked() {
    let search = || Search::among(17).told(told(17, &[9], &[10]));
    assert!(search().about_runs() + 3 < Search::among(17).about_runs());
    let went = seek(search(), red_from(10));
    assert_eq!(went.verdict, Verdict::Broke { good: 9, bad: 10 });
    assert_eq!(went.states.len(), 2);
    for culprit in 1..=16 {
        let search = Search::among(17).told(told(17, &[0], &[]));
        let went = seek(search, red_from(culprit));
        assert!(went.states.len() <= 5);
        assert!(matches!(went.verdict, Verdict::Broke { .. }));
    }
}

#[test]
fn a_copy_that_contradicts_the_talk_blames_nobody_and_excuses_nobody() {
    for culprit in 0..=9 {
        let search = Search::among(17).told(told(17, &[9], &[10]));
        let went = seek(search, red_from(culprit));
        assert_eq!(went.verdict, Verdict::FailsApart, "{culprit}");
    }
    for green in [0, 3, 15] {
        let search = Search::among(17).told(told(17, &[green], &[]));
        let went = seek(search, |_| Answer::Failed);
        assert_eq!(went.verdict, Verdict::FailsApart, "green at {green}");
    }
    let search = Search::among(17).told(told(17, &[9], &[10]));
    let went = seek(search, red_from(14));
    assert_eq!(went.verdict, Verdict::PassesApart);
}

#[test]
fn a_flickering_check_blames_nobody() {
    let mut dice = 0x9e37_79b9_7f4a_7c15_u64;
    let mut named = 0;
    for _ in 0..10_000 {
        let went = seek(Search::among(17), |_| {
            dice ^= dice << 13;
            dice ^= dice >> 7;
            dice ^= dice << 17;
            match dice.count_ones().is_multiple_of(2) {
                true => Answer::Passed,
                false => Answer::Failed,
            }
        });
        named += usize::from(matches!(went.verdict, Verdict::Broke { .. }));
    }
    assert!(named <= 100, "{named} of 10000 blamed somebody");
    let mut runs = 0;
    let every_other = seek(Search::among(17), |_| {
        runs += 1;
        match runs % 2 == 0 {
            true => Answer::Passed,
            false => Answer::Failed,
        }
    });
    assert!(matches!(every_other.verdict, Verdict::Unsteady { .. }));
}

#[test]
fn what_cannot_be_checked_widens_the_answer_and_does_not_make_it_up() {
    let went = seek(Search::among(17), |at| match at {
        7..=9 => Answer::Unknown,
        0..=6 => Answer::Passed,
        _ => Answer::Failed,
    });
    assert_eq!(went.verdict, Verdict::Broke { good: 6, bad: 10 });
    let nothing = seek(Search::among(17), |_| Answer::Unknown);
    assert_eq!(nothing.verdict, Verdict::Unknown);
    assert!(nothing.runs <= 9);
    let once_red = [Answer::Failed, Answer::Unknown];
    let mut answers = once_red.into_iter();
    let torn = seek(Search::among(2), |_| {
        answers.next().unwrap_or(Answer::Unknown)
    });
    assert!(matches!(torn.verdict, Verdict::Unsteady { .. }));
}

#[test]
fn a_check_that_was_always_red_or_is_green_here_blames_nobody() {
    let always = seek(Search::among(17), |_| Answer::Failed);
    assert_eq!(always.verdict, Verdict::Always { since: 0 });
    let green = seek(Search::among(17), |_| Answer::Passed);
    assert_eq!(green.verdict, Verdict::PassesApart);
    let alone = seek(Search::among(1), |_| Answer::Failed);
    assert_eq!(alone.verdict, Verdict::Always { since: 0 });
}

fn point(second: i64, moment: Moment, note: &str) -> Checkpoint {
    let taken_at = DateTime::<Utc>::UNIX_EPOCH + TimeDelta::seconds(second);
    Checkpoint {
        id: (second * 1000).to_string(),
        note: note.to_owned(),
        taken_at,
        left_out: Vec::new(),
        late: false,
        moment,
    }
}

fn a_talk() -> Vec<Vec<Checkpoint>> {
    vec![
        vec![point(10, Moment::Before, "Add coupons")],
        vec![point(20, Moment::After, "After the turn")],
        vec![
            point(30, Moment::Before, "Tidy the cart"),
            point(40, Moment::After, "After the turn"),
            point(50, Moment::Before, "Show the total"),
        ],
        vec![point(60, Moment::After, "After the turn")],
        Vec::new(),
    ]
}

#[test]
fn a_change_belongs_to_the_agent_or_to_the_person_and_to_the_message_before_it() {
    let talk = a_talk();
    let told = |good, bad| -> Vec<(String, Hand)> {
        let turns = turns_between(&talk, good, bad).into_iter();
        turns.map(|turn| (turn.message.note, turn.hand)).collect()
    };
    let said = |note: &str, hand| (note.to_owned(), hand);
    assert_eq!(told(0, 1), [said("Add coupons", Hand::Agent)]);
    assert_eq!(told(1, 2), [said("Add coupons", Hand::Person)]);
    assert_eq!(told(2, 3), [said("Show the total", Hand::Agent)]);
    assert_eq!(told(3, 4), [said("Show the total", Hand::Person)]);
    let both = [
        said("Add coupons", Hand::Person),
        said("Show the total", Hand::Agent),
    ];
    assert_eq!(told(1, 3), both);
}

#[test]
fn a_point_that_came_late_says_nothing_about_whose_the_change_is() {
    let mut talk = a_talk();
    talk[2][0].late = true;
    let turns = turns_between(&talk, 1, 2);
    assert_eq!(turns.len(), 1);
    assert_eq!(turns[0].message.note, "Tidy the cart");
    assert_eq!(turns[0].hand, Hand::NotKnown);
}

#[test]
fn a_record_counts_for_the_state_it_was_made_in() {
    let talk = a_talk();
    let at = |second: i64| DateTime::<Utc>::UNIX_EPOCH + TimeDelta::seconds(second);
    let nothing = told(5, &[], &[]);
    assert_eq!(told_by(&talk, &[]), nothing);
    let first_red_then_mended = [(at(15), false), (at(19), true), (at(55), false)];
    let wanted = told(5, &[1], &[3]);
    assert_eq!(told_by(&talk, &first_red_then_mended), wanted);
    let red = told(5, &[], &[2]);
    assert_eq!(told_by(&talk, &[(at(35), false)]), red);
    assert_eq!(told_by(&talk, &[(at(70), true)]), nothing);
    let mut twice = a_talk();
    twice[1].push(point(24, Moment::Before, "Is it well?"));
    twice[1].push(point(28, Moment::After, "After the turn"));
    let both = [(at(15), true), (at(26), false)];
    assert_eq!(told_by(&twice, &both), nothing, "it says both, so nothing");
}
