use ade_bridge::broke::{Culprit, Finding, NotChecked};
use ade_core::broke::{Answer, Hand, Turn};
use ade_core::proof::names_all_the_tests;
use ade_core::{Checkpoint, Moment};
use ade_services::Met;
use ade_words as say;

use crate::session::along::named;

const MOST_OF_A_NOTE: usize = 48;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Told {
    pub(super) headline: String,
    pub(super) beside: Vec<String>,
    pub(super) proof: Option<String>,
}

pub(super) fn brief(note: &str) -> String {
    if note.chars().count() <= MOST_OF_A_NOTE {
        return note.trim().trim_end_matches('.').to_owned();
    }
    let cut: String = note.chars().take(MOST_OF_A_NOTE).collect();
    let whole = cut
        .rsplit_once(' ')
        .map_or(cut.as_str(), |(words, _)| words);
    format!("{}…", whole.trim_end_matches([',', '.', ':', ' ']))
}

pub(super) fn called(check: &str) -> String {
    match names_all_the_tests(check) {
        true => say::capital(&say::proof::tests()),
        false => say::broke::own_check(check),
    }
}

fn message_before(states: &[Vec<Checkpoint>], at: usize) -> Option<&Checkpoint> {
    let mut points = states.iter().take(at).flatten();
    points.rfind(|point| point.moment == Moment::Before)
}

pub(super) fn message_at(states: &[Vec<Checkpoint>], at: usize) -> Option<&Checkpoint> {
    message_before(states, at).or_else(|| {
        let mut points = states.iter().flatten();
        points.find(|point| point.moment == Moment::Before)
    })
}

pub(super) fn checks(states: &[Vec<Checkpoint>], at: usize) -> String {
    if at + 1 == states.len() {
        return say::broke::checks_now().to_owned();
    }
    match message_before(states, at) {
        Some(message) => say::broke::checks_after(brief(&message.note)),
        None => say::broke::checks_at_first().to_owned(),
    }
}

pub(super) fn place(states: &[Vec<Checkpoint>], at: usize, answer: Option<Answer>) -> String {
    let place = match message_before(states, at) {
        _ if at + 1 == states.len() => say::broke::now().to_owned(),
        Some(message) => say::broke::after(brief(&message.note)),
        None => say::broke::at_first().to_owned(),
    };
    let answer = answer.map(|answer| match answer {
        Answer::Passed => say::broke::passed(),
        Answer::Failed => say::broke::failed(),
        Answer::Unknown => say::broke::not_checked(),
    });
    match answer {
        Some(answer) => format!("{place}: {answer}"),
        None => place,
    }
}

fn who(turn: &Turn) -> String {
    let note = brief(&turn.message.note);
    match turn.hand {
        Hand::Person => say::broke::by_hand(note),
        Hand::Agent | Hand::NotKnown => say::broke::quoted(note),
    }
}

fn culprit(culprit: &Culprit) -> Told {
    let changed = say::broke::changed(culprit.changes.len());
    let (headline, more) = match culprit.turns.as_slice() {
        [turn] => {
            let note = brief(&turn.message.note);
            match turn.hand {
                Hand::Person => (say::broke::broke_by_hand(note), None),
                Hand::Agent => (say::broke::broke_after(note), None),
                Hand::NotKnown => (
                    say::broke::broke_after(note),
                    Some(say::broke::who_is_not_known().to_owned()),
                ),
            }
        }
        turns => {
            let names: Vec<String> = turns.iter().map(who).collect();
            (
                say::broke::broke_in_one_of(turns.len()),
                Some(names.join(", ")),
            )
        }
    };
    let between = (culprit.not_checked > 0 && culprit.turns.len() > 1)
        .then(|| say::broke::between_not_checked().to_owned());
    let beside = [Some(changed), more, between];
    Told {
        headline,
        beside: beside.into_iter().flatten().collect(),
        proof: Some(say::broke::runs_agree(culprit.runs)),
    }
}

pub(super) fn bases(met: &[Met]) -> Option<String> {
    let named = |met: &Met| match met.is_here {
        true => met.name.clone(),
        false => say::broke::far_base(&met.name),
    };
    let names: Vec<String> = met.iter().map(named).collect();
    (!names.is_empty()).then(|| say::broke::meets_a_base(names.join("; ")))
}

fn why(reasons: &[(usize, NotChecked)]) -> String {
    match reasons.last().map(|(_, why)| why) {
        Some(NotChecked::NotStarted) | None => say::broke::does_not_start().to_owned(),
        Some(NotChecked::TooLong) => say::broke::ran_too_long().to_owned(),
        Some(NotChecked::DoesNotBuild) => say::broke::does_not_build().to_owned(),
        Some(NotChecked::Lacks(names)) => say::broke::lacks(named(names)),
    }
}

pub(super) fn found(finding: &Finding) -> Told {
    let told = |headline: &str, beside: String| Told {
        headline: headline.to_owned(),
        beside: vec![beside],
        proof: None,
    };
    match finding {
        Finding::Broke(found) => culprit(found),
        Finding::Always { since: 0 } => told(
            say::broke::fails_at_first(),
            say::broke::nobody_broke_it().to_owned(),
        ),
        Finding::Always { .. } => told(
            say::broke::fails_everywhere(),
            say::broke::no_green_place().to_owned(),
        ),
        Finding::Unsteady { .. } => {
            told(say::broke::unsteady(), say::broke::same_files().to_owned())
        }
        Finding::FailsApart => told(
            say::broke::fails_apart(),
            say::broke::it_passed_here().to_owned(),
        ),
        Finding::PassesApart => told(
            say::broke::passes_apart(),
            say::broke::not_the_files().to_owned(),
        ),
        Finding::NotChecked(reasons) => told(say::broke::nothing_checked(), why(reasons)),
        Finding::BaseNotKnown => told(
            say::broke::did_not_work(),
            say::broke::base_not_known().to_owned(),
        ),
        Finding::Trouble(reason) => told(say::broke::did_not_work(), reason.clone()),
        Finding::Stopped => told(say::broke::find_when(), String::new()),
    }
}

#[cfg(test)]
mod tests {
    use ade_core::ProvenChange;
    use ade_words::{Tongue, here};
    use chrono::{DateTime, TimeDelta, Utc};

    use super::*;

    fn point(minute: i64, moment: Moment, note: &str) -> Checkpoint {
        Checkpoint {
            id: minute.to_string(),
            note: note.to_owned(),
            taken_at: DateTime::<Utc>::UNIX_EPOCH + TimeDelta::minutes(minute),
            left_out: Vec::new(),
            late: false,
            moment,
        }
    }

    fn turn(note: &str, hand: Hand) -> Turn {
        Turn {
            message: point(1, Moment::Before, note),
            hand,
        }
    }

    fn broke(turns: Vec<Turn>, not_checked: usize) -> Finding {
        let change = |path: &str| ProvenChange {
            path: path.to_owned(),
            added: 1,
            removed: 0,
        };
        Finding::Broke(Box::new(Culprit {
            turns,
            changes: vec![change("a"), change("b"), change("c")],
            back_to: None,
            not_checked,
            runs: 12,
            trees: (String::new(), String::new()),
        }))
    }

    #[test]
    fn a_place_is_called_by_the_message_before_it() {
        let states = [
            vec![point(1, Moment::Before, "Add coupons")],
            vec![
                point(2, Moment::After, "After the turn"),
                point(3, Moment::Before, "Show the total"),
            ],
            vec![point(4, Moment::After, "After the turn")],
        ];
        assert_eq!(place(&states, 0, None), "Before the first message");
        let passed = Some(Answer::Passed);
        assert_eq!(place(&states, 1, passed), "After “Add coupons”: passed");
        assert_eq!(place(&states, 2, None), "As it is now");
        assert_eq!(checks(&states, 1), "Checking after “Add coupons”");
        let led_to = |at| message_at(&states, at).map(|message| message.note.as_str());
        assert_eq!(led_to(0), Some("Add coupons"));
        assert_eq!(led_to(2), Some("Show the total"));
    }

    #[test]
    fn a_finding_names_the_message_or_says_that_it_does_not_know() {
        let agent = found(&broke(vec![turn("Add coupons", Hand::Agent)], 0));
        assert_eq!(agent.headline, "Broke after “Add coupons”");
        assert_eq!(agent.beside, ["3 files changed"]);
        assert_eq!(agent.proof.as_deref(), Some("12 runs agree"));
        let mine = found(&broke(vec![turn("Add coupons", Hand::Person)], 0));
        assert_eq!(mine.headline, "Broke by your edits after “Add coupons”");
        let nobody = found(&broke(vec![turn("Add coupons", Hand::NotKnown)], 0));
        assert_eq!(nobody.beside.len(), 2);
        let two = vec![turn("Add", Hand::Agent), turn("Total", Hand::Person)];
        let two = found(&broke(two, 1));
        assert_eq!(two.headline, "Broke in one of 2 places");
        assert_eq!(two.beside[1], "“Add”, your edits after “Total”");
        let unsteady = found(&Finding::Unsteady { at: 3 });
        assert!(unsteady.beside[0].contains("no message is named"));
    }

    #[test]
    fn the_tests_are_called_as_in_the_chat_and_an_own_check_by_its_name() {
        let _russian = here(Tongue::Russian);
        assert_eq!(called("tests"), "Тесты");
        assert_eq!(called("analyze"), "Проверка «analyze»");
    }

    #[test]
    fn a_long_message_is_cut_between_words() {
        let long = "Take the totals out of the summary, and put them where the list ends";
        assert_eq!(brief(long), "Take the totals out of the summary, and put…");
        assert_eq!(brief("Add coupons."), "Add coupons");
    }

    #[test]
    fn the_bases_the_old_code_will_meet_are_named_before_the_search() {
        let met = |name: &str, is_here| Met {
            name: name.to_owned(),
            is_here,
        };
        assert_eq!(bases(&[]), None);
        let both = bases(&[met("harbor_dev", true), met("live", false)]).unwrap();
        assert!(
            both.ends_with("harbor_dev; live, not on this Mac"),
            "{both}"
        );
    }
}
