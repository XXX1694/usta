use ade_core::{Since, StoreCopy, WayBack};
use chrono::Local;
use gpui_kit::{App, Entity, Window};

use crate::cockpit::Cockpit;
use crate::dialogs::{self, Question, Weight};
use crate::format::{counted, disk};
use crate::storage::Opening;

pub(super) const GO_BACK: &str = "Go back";
const DAY: &str = "%-d %B";
const MOMENT: &str = "%-d %B, %H:%M";
const STAYS: &str = "The newer history stays beside it as a file.";

pub(super) fn advice(way: &WayBack) -> String {
    let day = told(&way.copy, DAY);
    format!("The newest Usta reads it. Or go on with the copy of {day}, nothing is deleted.")
}

pub(super) fn no_room(needs: u64) -> String {
    let needs = disk(needs);
    format!("The copy needs {needs} of free disk. Make room and use it, or get the newest Usta.")
}

pub(super) fn ask(cockpit: &Entity<Cockpit>, way: &WayBack, window: &mut Window, cx: &mut App) {
    let (cockpit, copy) = (cockpit.clone(), way.copy.file.clone());
    let question = Question {
        title: format!("Go back to {}?", told(&way.copy, MOMENT)).into(),
        note: note(way).into(),
        answer: GO_BACK,
        weight: Weight::Usual,
    };
    dialogs::ask(question, window, cx, move |_, cx| {
        let opening = Opening::Back(copy.clone());
        cockpit.update(cx, |cockpit, cx| cockpit.open_history(opening, cx));
    });
}

fn told(copy: &StoreCopy, format: &str) -> String {
    let taken_at = copy.taken_at.with_timezone(&Local);
    taken_at.format(format).to_string()
}

fn note(way: &WayBack) -> String {
    let (sessions, projects) = (
        many(way.copy.sessions, "session"),
        many(way.copy.projects, "project"),
    );
    let lost = lost(way.since);
    format!("The copy has {sessions} in {projects}. {lost} {STAYS}")
}

fn lost(since: Option<Since>) -> String {
    let Some(Since { begun, went_on }) = since else {
        return "It lacks what was written later.".to_owned();
    };
    match (begun, went_on) {
        (0, 0) => "Nothing was written after it.".to_owned(),
        (begun, 0) => format!("It lacks {} begun later.", many(begun, "session")),
        (0, went_on) => format!(
            "It lacks the latest messages of {}.",
            many(went_on, "session")
        ),
        (begun, went_on) => format!(
            "It lacks {} begun later and the latest messages of {went_on} more.",
            many(begun, "session")
        ),
    }
}

fn many(count: u64, noun: &str) -> String {
    counted(usize::try_from(count).unwrap_or(usize::MAX), noun)
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use ade_core::StoreTrouble;
    use chrono::TimeZone as _;

    use super::super::{about_history, rules};
    use super::*;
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
