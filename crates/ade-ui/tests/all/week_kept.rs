use std::fs;
use std::os::unix::fs::PermissionsExt as _;

use ade_core::time;
use ade_core::week::{KEPT_ANSWERS, Opened, Week, WeekAsk};
use ade_ui::{ids, prefs, toasts};
use chrono::{DateTime, Local, Utc};
use gpui_kit::test::TestWindowExt;
use gpui_kit::{ElementId, TestAppContext, VisualTestContext};

use crate::support::kept::{Kept, kept, open};
use crate::support::settings::click;
use crate::support::{frame, wait_until};
use crate::week::{at_the_chapter, copied, is_there, label, noon};

const EARLIER: &str = "The panel jumps when I change the tab.";
const LATER: &str = "The queue began an hour late.";
const REFUSED: &str = "Could not be forgotten. Details are in the log.";
const PARTS: [&str; 14] = [
    "New task",
    "Preview",
    "Editor",
    "Send to phone",
    "Device board",
    "Voice",
    "Variants",
    "Changes",
    "Terminal",
    "Team",
    "Commits",
    "Files",
    "Services",
    "Command palette",
];

fn answered(kept: &Kept, at: DateTime<Utc>, words: &str) {
    let words = words.into();
    let ask = WeekAsk::Answered { at, words };
    kept.store.keeps_of_the_week(&ask).unwrap();
}

fn row_of(at: DateTime<Utc>) -> ElementId {
    ids::answer_of(at.timestamp_millis())
}

fn kept_words(kept: &Kept) -> Vec<String> {
    let answers = kept.store.answers_of_the_weeks().unwrap();
    let words = answers.iter().map(|answer| answer.words.in_the_clear());
    words.map(str::to_owned).collect()
}

fn said_under(cx: &mut VisualTestContext, setting: &str) -> String {
    let told = cx.update(|window, _| {
        let name = window.try_find(ids::setting_name(setting))?;
        name.description().map(str::to_owned)
    });
    told.expect("the words under the switch")
}

#[gpui_kit::test]
fn the_chapter_names_every_part_that_is_counted_before_anything_is_counted(
    cx: &mut TestAppContext,
) {
    time::hold(noon(28));
    let kept = kept(0);
    let (shell, cx) = open(cx, &kept, &[]);
    cx.executor().allow_parking();
    at_the_chapter(&shell, cx);
    assert!(kept.store.opened_by_week().unwrap().is_empty());
    assert_eq!(PARTS.len(), Opened::ALL.len());
    let told = said_under(cx, "Count what I open");
    let named = format!(": {}", PARTS.join(", "));
    assert!(told.ends_with(&named), "{told}");
    assert!(
        told.starts_with("The numbers never leave this Mac."),
        "{told}"
    );
    assert!(!told.to_lowercase().contains("night queue"), "{told}");
    let counts = cx.update(|_, cx| prefs::current(cx).counts_what_opens);
    assert!(
        counts,
        "and the switch that stops it stands beside the names"
    );
}

#[gpui_kit::test]
fn the_chapter_says_how_many_answers_are_kept_and_when_the_card_stays_away(
    cx: &mut TestAppContext,
) {
    time::hold(noon(28));
    let kept = kept(0);
    let (shell, cx) = open(cx, &kept, &[]);
    cx.executor().allow_parking();
    at_the_chapter(&shell, cx);
    let told = said_under(cx, "Ask once a week what was in the way");
    let limit = format!("The last {KEPT_ANSWERS} answers are kept");
    assert!(told.contains(&limit), "{told}");
    assert!(told.starts_with("Answers never leave this Mac."), "{told}");
    assert!(
        told.contains("older ones are deleted by themselves"),
        "{told}"
    );
    assert!(told.contains("works or waits for you"), "{told}");
}

#[gpui_kit::test]
fn one_answer_is_forgotten_from_its_row_and_the_others_stay(cx: &mut TestAppContext) {
    time::hold(noon(28));
    let kept = kept(0);
    answered(&kept, noon(14), EARLIER);
    answered(&kept, noon(21), LATER);
    let (shell, cx) = open(cx, &kept, &[]);
    cx.executor().allow_parking();
    at_the_chapter(&shell, cx);
    let (earlier, later) = (row_of(noon(14)), row_of(noon(21)));
    wait_until(cx, "the answers on the page", |cx| {
        is_there(cx, earlier.clone()) && is_there(cx, later.clone())
    });
    let forget = ids::forget_answer(noon(14).timestamp_millis());
    assert_eq!(
        label(cx, forget.clone()).as_deref(),
        Some("Forget the answer of 14 December")
    );
    click(forget, cx);
    wait_until(cx, "the answer to be forgotten", |cx| {
        kept_words(&kept) == [LATER] && !is_there(cx, earlier.clone())
    });
    assert!(is_there(cx, later));
    let text = format!("Usta: what was in the way\n21 December: {LATER}");
    assert_eq!(
        label(cx, ids::SETTINGS_ANSWERS).as_deref(),
        Some(text.as_str())
    );
    click(ids::SETTINGS_COPY_ANSWERS, cx);
    assert_eq!(copied(cx), text, "what was forgotten is not copied");
}

fn is_told(cx: &mut VisualTestContext, words: &str) -> bool {
    let shown = cx.update(|_, cx| toasts::shown(cx));
    shown.iter().any(|toast| *toast.message() == *words)
}

#[gpui_kit::test]
fn an_answer_the_way_back_cannot_forget_keeps_its_row_and_the_way_back_stays(
    cx: &mut TestAppContext,
) {
    let kept = kept(0);
    let at = time::now() - chrono::Duration::days(2);
    answered(&kept, at, EARLIER);
    let way_back = kept.a_way_back();
    let is_open_to = |mode| {
        let closed = fs::Permissions::from_mode(mode);
        fs::set_permissions(&way_back, closed).unwrap();
    };
    is_open_to(0o000);
    let (shell, cx) = open(cx, &kept, &[]);
    cx.executor().allow_parking();
    at_the_chapter(&shell, cx);
    let row = row_of(at);
    wait_until(cx, "the answer on the page", |cx| is_there(cx, row.clone()));
    let forget = ids::forget_answer(at.timestamp_millis());

    click(forget.clone(), cx);
    wait_until(cx, "the forgetting to be answered", |cx| {
        is_told(cx, REFUSED) || !is_there(cx, row.clone())
    });
    assert!(is_told(cx, REFUSED), "the person is told");
    assert!(is_there(cx, row.clone()), "the row stays to be forgotten");
    assert_eq!(kept_words(&kept), [EARLIER]);
    assert!(way_back.exists(), "the way back stays");

    is_open_to(0o600);
    click(forget, cx);
    wait_until(cx, "the answer to be forgotten", |cx| {
        kept_words(&kept).is_empty() && !is_there(cx, row.clone())
    });
    assert!(way_back.exists(), "the way back stays");
}

#[gpui_kit::test]
fn two_answers_forgotten_one_right_after_the_other_both_leave(cx: &mut TestAppContext) {
    time::hold(noon(28));
    let kept = kept(0);
    answered(&kept, noon(14), EARLIER);
    answered(&kept, noon(21), LATER);
    let (shell, cx) = open(cx, &kept, &[]);
    cx.executor().allow_parking();
    at_the_chapter(&shell, cx);
    let (earlier, later) = (row_of(noon(14)), row_of(noon(21)));
    wait_until(cx, "the answers on the page", |cx| {
        is_there(cx, earlier.clone()) && is_there(cx, later.clone())
    });
    cx.update(|window, cx| {
        for at in [noon(14), noon(21)] {
            window.click(ids::forget_answer(at.timestamp_millis()), cx);
        }
    });
    wait_until(cx, "both answers to be forgotten", |cx| {
        kept_words(&kept).is_empty()
            && !is_there(cx, earlier.clone())
            && !is_there(cx, later.clone())
    });
}

#[gpui_kit::test]
fn all_answers_are_forgotten_only_after_the_person_said_so(cx: &mut TestAppContext) {
    time::hold(noon(28));
    let kept = kept(0);
    answered(&kept, noon(14), EARLIER);
    answered(&kept, noon(21), LATER);
    let this = Week::of(time::now(), &Local);
    let opened = Opened::Editor;
    let counted = WeekAsk::Opened { week: this, opened };
    kept.store.keeps_of_the_week(&counted).unwrap();
    let (shell, cx) = open(cx, &kept, &[]);
    cx.executor().allow_parking();
    at_the_chapter(&shell, cx);
    let row = row_of(noon(14));
    wait_until(cx, "the answers on the page", |cx| {
        is_there(cx, row.clone())
    });
    click(ids::SETTINGS_FORGET_ANSWERS, cx);
    let asked = label(cx, ids::QUESTION_NOTE);
    let leave = "They are deleted for good. Copy them first if you want to keep them.";
    assert_eq!(asked.as_deref(), Some(leave), "the person is asked first");
    assert_eq!(kept_words(&kept).len(), 2, "nothing went yet");
    click(ids::QUESTION_CANCEL, cx);
    frame(cx);
    assert_eq!(kept_words(&kept).len(), 2, "the person kept them");
    assert!(is_there(cx, row.clone()));
    click(ids::SETTINGS_FORGET_ANSWERS, cx);
    click(ids::QUESTION_ANSWER, cx);
    wait_until(cx, "the answers to be forgotten", |cx| {
        kept_words(&kept).is_empty() && !is_there(cx, row.clone())
    });
    assert!(!is_there(cx, ids::SETTINGS_FORGET_ANSWERS));
    assert!(
        is_there(cx, ids::SETTINGS_ANSWERS),
        "the page says that there are no answers"
    );
    assert_eq!(kept.store.opened_by_week().unwrap().len(), 1);
    let last = kept.store.asked_what_was_in_the_way().unwrap().last;
    assert_eq!(last, Some(noon(21)), "the week stays asked");
}

#[gpui_kit::test]
fn a_week_older_than_the_eight_is_neither_shown_nor_copied(cx: &mut TestAppContext) {
    let kept = kept(0);
    let this = Week::of(noon(28), &Local);
    for (back, opened) in [(9, Opened::Editor), (2, Opened::Preview)] {
        time::hold(noon(28) - chrono::TimeDelta::weeks(back));
        let week = Week::of(time::now(), &Local);
        let counted = WeekAsk::Opened { week, opened };
        kept.store.keeps_of_the_week(&counted).unwrap();
    }
    assert_eq!(kept.store.opened_by_week().unwrap().len(), 2);
    time::hold(noon(28));
    let (shell, cx) = open(cx, &kept, &[]);
    cx.executor().allow_parking();
    cx.update(|_, cx| prefs::change(cx, |prefs| prefs.counts_what_opens = false));
    at_the_chapter(&shell, cx);
    let row = |week: Week| ids::opened_in_week(week.first_day().to_string());
    wait_until(cx, "the weeks on the page", |cx| {
        is_there(cx, row(this.earlier(2)))
    });
    assert!(!is_there(cx, row(this.earlier(9))));
    let text = "Usta: what was opened on this Mac, by week\nWeek of Dec 14: Preview 1";
    assert_eq!(label(cx, ids::SETTINGS_OPENED).as_deref(), Some(text));
    click(ids::SETTINGS_COPY_OPENED, cx);
    assert_eq!(copied(cx), text);
}
