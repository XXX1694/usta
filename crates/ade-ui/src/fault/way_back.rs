use ade_core::{Since, StoreCopy, WayBack};
use ade_words::{self as say, figures};
use chrono::{Datelike as _, Local};
use gpui_kit::{App, Entity, Window};

use super::{Phrase, Phrased as _};
use crate::cockpit::Cockpit;
use crate::dialogs::{self, Question, Weight};
use crate::format::disk;
use crate::storage::Opening;

const DAY: bool = false;
const MOMENT: bool = true;

pub(super) fn advice(way: &WayBack) -> Phrase {
    let copy = way.copy.clone();
    (move || say::fault::or_the_copy_of(told(&copy, DAY))).phrase()
}

pub(super) fn no_room(needs: u64) -> Phrase {
    (move || say::fault::copy_needs_room(disk(needs))).phrase()
}

pub(super) fn ask(cockpit: &Entity<Cockpit>, way: &WayBack, window: &mut Window, cx: &mut App) {
    let (cockpit, copy) = (cockpit.clone(), way.copy.file.clone());
    let question = Question {
        title: say::fault::go_back_to(told(&way.copy, MOMENT)).into(),
        note: note(way).into(),
        answer: say::fault::go_back(),
        weight: Weight::Usual,
    };
    dialogs::ask(question, window, cx, move |_, cx| {
        let opening = Opening::Back(copy.clone());
        cockpit.update(cx, |cockpit, cx| cockpit.open_history(opening, cx));
    });
}

fn told(copy: &StoreCopy, with_the_hour: bool) -> String {
    let taken_at = copy.taken_at.with_timezone(&Local);
    let month = usize::try_from(taken_at.month0()).unwrap_or_default();
    let day = figures::day_in_full(month, taken_at.day());
    match with_the_hour {
        true => say::fault::day_and_hour(day, taken_at.format("%H:%M")),
        false => day,
    }
}

fn note(way: &WayBack) -> String {
    say::fault::copy_has(
        say::count::sessions(whole(way.copy.sessions)),
        say::count::projects(whole(way.copy.projects)),
        lost(way.since),
        say::fault::newer_history_stays_beside(),
    )
}

fn lost(since: Option<Since>) -> String {
    let Some(Since { begun, went_on }) = since else {
        return say::fault::it_lacks_what_was().to_owned();
    };
    match (whole(begun), whole(went_on)) {
        (0, 0) => say::fault::nothing_was_written_after().to_owned(),
        (begun, 0) => say::fault::lacks_begun(begun),
        (0, went_on) => say::fault::lacks_latest(went_on),
        (begun, went_on) => say::fault::lacks_both(begun, went_on),
    }
}

fn whole(count: u64) -> usize {
    usize::try_from(count).unwrap_or(usize::MAX)
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use ade_core::StoreTrouble;
    use chrono::TimeZone as _;

    use super::super::{about_history, rules};
    use super::*;

    const STAYS: &str = "The newer history stays beside it as a file.";
    use crate::storage::Shut;

    fn way(since: Option<Since>) -> WayBack {
        let taken_at = Local.with_ymd_and_hms(2026, 9, 24, 18, 15, 0).unwrap();
        WayBack {
            copy: StoreCopy {
                file: PathBuf::from("/data/copies/usta-v9.db"),
                taken_at: taken_at.to_utc(),
                schema: 9,
                projects: 1,
                sessions: 8,
            },
            since,
        }
    }

    #[test]
    fn the_copy_is_offered_with_its_day_and_with_the_room_it_needs() {
        for (needs, said) in [(None, "24 September"), (Some(1_234 << 20), "1.2 GB")] {
            let fault = about_history(&Shut {
                trouble: StoreTrouble::Newer,
                said: String::new(),
                file: PathBuf::from("/data/usta.db"),
                needs,
                way_back: Some(Box::new(way(None))),
            });
            assert!(fault.advice().contains(said), "{fault:?}");
            assert_eq!(fault.also.as_ref().unwrap().label(), "Use the copy…");
            rules::hold_for(&[fault]);
        }
    }

    #[test]
    fn what_is_in_the_copy_and_what_is_missing_is_said_before_the_press() {
        for (since, said) in [
            (None, "It lacks what was written later."),
            (Some((0, 0)), "Nothing was written after it."),
            (Some((1, 0)), "It lacks 1 session begun later."),
            (Some((0, 2)), "It lacks the latest messages of 2 sessions."),
            (
                Some((3, 2)),
                "It lacks 3 sessions begun later and the latest messages of 2 more.",
            ),
        ] {
            let since = since.map(|(begun, went_on)| Since { begun, went_on });
            assert_eq!(
                note(&way(since)),
                format!("The copy has 8 sessions in 1 project. {said} {STAYS}")
            );
        }
        assert_eq!(told(&way(None).copy, MOMENT), "24 September, 18:15");
    }
}
