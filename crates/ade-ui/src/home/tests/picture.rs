use std::path::PathBuf;
use std::sync::Arc;

use ade_core::{AgentStatus, BusEvent, QueueStep, time};
use ade_words::{Tongue, said_in};
use chrono::{DateTime, Local, TimeDelta, TimeZone, Utc};
use gpui_kit::test::TestWindowExt as _;
use gpui_kit::{ClipboardEntry, ImageFormat, TestAppContext};

use super::summary::{Night, a_night_in_two_projects};
use super::{Desk, RESTED, desk, edited, told};
use crate::home::night::picture::{self, Numbers};
use crate::ids;
use crate::shortcuts::CopyNightPicture;

const TONGUES: [Tongue; 3] = [Tongue::English, Tongue::Russian, Tongue::Kazakh];
const DOWNLOAD: &str = "github.com/XXX1694/usta/releases/latest";
const STAYS_HERE: [&str; 9] = [
    "harbor",
    "atlas",
    "/work",
    "/users",
    "anna",
    "sk-ant",
    "usta/rates",
    "pull/12",
    "do it",
];
const TWICE: u32 = 2;
const KEPT_IN: &str = "USTA_KEEP_PICTURES";
const MENU: &str = "popup-menu";
const ACTS: [&str; 3] = ["Mark all as seen", "Copy summary", "Copy picture"];

impl Desk<'_> {
    fn numbers(&mut self) -> Option<Numbers> {
        let shell = &self.shell;
        let cockpit = shell.read_with(self.cx, |shell, _| shell.cockpit().clone());
        self.cx.update(|_, cx| picture::numbers(cockpit.read(cx)))
    }

    fn menu(&mut self) -> Vec<String> {
        self.click(ids::HOME_AWAY_MORE);
        self.cx.update(|window, _| {
            let items = window.within(MENU).elements();
            let named = items.iter().filter_map(|item| item.label());
            named.map(str::to_owned).collect()
        })
    }

    fn copied_picture(&mut self) -> Option<Vec<u8>> {
        let copied = self.cx.update(|_, cx| cx.read_from_clipboard())?;
        copied.into_entries().find_map(|entry| match entry {
            ClipboardEntry::Image(image) if image.format == ImageFormat::Png => Some(image.bytes),
            _ => None,
        })
    }
}

fn read(drawn: &str) -> String {
    let parts = drawn.split('<').filter_map(|part| part.split_once('>'));
    let words: String = parts.map(|(_, words)| words).collect();
    words.trim().to_owned()
}

#[gpui_kit::test]
fn the_picture_counts_what_the_morning_counts(cx: &mut TestAppContext) {
    let Night { mut desk, tasks } = a_night_in_two_projects(cx);
    let numbers = desk.numbers().unwrap();
    let over = tasks.iter().filter(|task| task.step.is_over()).count();
    let worked = u64::try_from(over).unwrap() * 54 * 60;
    let counted = (numbers.done, numbers.all, numbers.checked, numbers.seconds);
    assert_eq!(counted, (1, 3, 1, worked));
    let sentence = desk.sentence();
    assert!(
        sentence.contains(" 1 of 3 are done, 1 checked."),
        "{sentence}"
    );
    let head = desk.summary(Tongue::English).unwrap();
    assert_eq!(
        head.starts_with("Overnight"),
        numbers.is_of_a_night,
        "{head}"
    );
    let night = Numbers {
        is_of_a_night: true,
        ..numbers
    };
    let card = said_in(Tongue::English, || picture::card(night));
    assert_eq!(
        card.words(),
        [
            "Usta",
            "Night queue",
            "1 / 3",
            "task done",
            "1",
            "passed its checks",
            "1 h 48 min",
            "of agent work",
            DOWNLOAD,
        ]
    );
    let by_day = Numbers {
        is_of_a_night: false,
        ..numbers
    };
    let card = said_in(Tongue::Russian, || picture::card(by_day));
    assert_eq!(
        card.words(),
        [
            "Usta",
            "Очередь",
            "1 / 3",
            "задача готова",
            "1",
            "прошла проверки",
            "1\u{a0}ч 48\u{a0}мин",
            "работы агентов",
            DOWNLOAD,
        ]
    );
}

fn at_the_hour(hour: u32) -> DateTime<Utc> {
    let here = Local.with_ymd_and_hms(2026, 6, 10, hour, 0, 0).unwrap();
    here.with_timezone(&Utc)
}

fn titled(desk: &mut Desk<'_>) -> (String, bool, String) {
    let head = desk.summary(Tongue::English).unwrap();
    let numbers = desk.numbers().unwrap();
    let card = said_in(Tongue::English, || picture::card(numbers));
    (head, numbers.is_of_a_night, card.title)
}

#[gpui_kit::test]
fn the_queue_of_a_night_is_titled_night_queue(cx: &mut TestAppContext) {
    time::hold(at_the_hour(8));
    let Night { mut desk, .. } = a_night_in_two_projects(cx);
    let (head, is_of_a_night, title) = titled(&mut desk);
    assert!(head.starts_with("Overnight "), "{head}");
    assert!(is_of_a_night, "nine hours up to eight in the morning");
    assert_eq!(title, "Night queue");
}

#[gpui_kit::test]
fn the_queue_of_a_day_away_is_titled_queue(cx: &mut TestAppContext) {
    time::hold(at_the_hour(18));
    let Night { mut desk, .. } = a_night_in_two_projects(cx);
    let (head, is_of_a_night, title) = titled(&mut desk);
    assert!(head.starts_with("While you were away, "), "{head}");
    assert!(!is_of_a_night, "nine hours up to six in the evening");
    assert_eq!(title, "Queue");
}

#[test]
fn the_numbers_of_a_night_are_worded_in_three_languages() {
    let all_done = Numbers {
        done: 12,
        all: 12,
        checked: 9,
        seconds: 5 * 3600 + 11 * 60 + 1,
        is_of_a_night: true,
    };
    let words = |tongue| said_in(tongue, || picture::card(all_done).words().join("|"));
    assert_eq!(
        words(Tongue::English),
        format!(
            "Usta|Night queue|12|tasks done|9|passed their checks|5 h 12 min|of agent \
             work|{DOWNLOAD}"
        )
    );
    assert_eq!(
        words(Tongue::Russian),
        format!(
            "Usta|Ночная очередь|12|задач готово|9|прошли проверки|5\u{a0}ч 12\u{a0}мин|работы \
             агентов|{DOWNLOAD}"
        )
    );
    assert_eq!(
        words(Tongue::Kazakh),
        format!(
            "Usta|Түнгі кезек|12|тапсырма дайын|9|тексеруден өтті|5\u{a0}сағ 12\u{a0}мин|агенттер \
             жұмысы|{DOWNLOAD}"
        )
    );
    let short = Numbers {
        seconds: 40,
        ..all_done
    };
    let lasted = |numbers: Numbers| {
        let card = said_in(Tongue::English, || picture::card(numbers));
        card.counts[2].figure.clone()
    };
    assert_eq!(lasted(short), "1 min");
    let whole_hours = Numbers {
        seconds: 26 * 3600,
        ..all_done
    };
    assert_eq!(lasted(whole_hours), "26 h");
    let untimed = Numbers {
        seconds: 0,
        ..all_done
    };
    let card = picture::card(untimed);
    assert_eq!(card.counts.len(), 2, "a time nobody measured is not drawn");
}

#[gpui_kit::test]
fn nothing_of_a_project_a_task_or_a_person_reaches_the_picture(cx: &mut TestAppContext) {
    let Night { mut desk, tasks } = a_night_in_two_projects(cx);
    let numbers = desk.numbers().unwrap();
    let summary = desk.summary(Tongue::English).unwrap().to_lowercase();
    let of_tasks = tasks.iter().flat_map(|task| task.text.split_whitespace());
    let of_tasks = of_tasks.filter(|word| word.chars().count() > 3);
    let kept: Vec<String> = of_tasks.chain(STAYS_HERE).map(str::to_lowercase).collect();
    let told_elsewhere = kept.iter().filter(|word| summary.contains(*word)).count();
    assert!(told_elsewhere > 5, "the summary names them: {summary}");
    for tongue in TONGUES {
        let drawn = said_in(tongue, || picture::svg(numbers)).to_lowercase();
        let card = said_in(tongue, || picture::card(numbers));
        for word in &kept {
            assert!(!drawn.contains(word), "{tongue:?}: {word} in {drawn}");
        }
        let words = card.words().concat().to_lowercase();
        assert_eq!(read(&drawn), words, "{tongue:?}: these words and no other");
    }
}

fn is_the_card(png: &[u8]) {
    let shown = image::load_from_memory(png).unwrap().to_rgba8();
    let size = (shown.width(), shown.height());
    assert_eq!(size, (640 * TWICE, 360 * TWICE), "exact at twice its size");
    assert_eq!(shown.get_pixel(2, 2).0, [5, 5, 5, 255], "the black page");
    let turquoise = |dot: &&image::Rgba<u8>| dot.0[1] > 180 && dot.0[0] < 90 && dot.0[2] > 150;
    let mark = shown.pixels().filter(turquoise).count();
    assert!(mark > 800, "the mark of Usta is there: {mark} dots");
}

#[gpui_kit::test]
fn every_language_gives_a_picture_of_the_same_size(cx: &mut TestAppContext) {
    cx.update(gpui_kit::init);
    let usual = Numbers {
        done: 12,
        all: 14,
        checked: 9,
        seconds: 5 * 3600 + 12 * 60,
        is_of_a_night: true,
    };
    let longest = Numbers {
        done: 128,
        all: 130,
        checked: 128,
        seconds: 23 * 3600 + 59 * 60,
        is_of_a_night: false,
    };
    let kept = std::env::var_os(KEPT_IN).map(PathBuf::from);
    for (night, name) in [(usual, "night"), (longest, "longest")] {
        for (tongue, code) in TONGUES.into_iter().zip(["en", "ru", "kk"]) {
            let drawn = said_in(tongue, || picture::svg(night));
            let png = cx.update(|cx| crate::drawing::png(&drawn, 1.0, &cx.svg_renderer()));
            let png = png.unwrap();
            is_the_card(&png);
            if let Some(folder) = &kept {
                std::fs::write(folder.join(format!("{name}-{code}.png")), &png).unwrap();
            }
        }
    }
}

#[gpui_kit::test]
fn the_picture_is_offered_after_a_night_and_goes_to_the_clipboard_as_a_png(
    cx: &mut TestAppContext,
) {
    let Night { mut desk, .. } = a_night_in_two_projects(cx);
    let menu = desk.menu();
    assert_eq!(menu, ACTS);
    assert_eq!(desk.copied_picture(), None);
    desk.cx
        .update(|window, cx| window.within(MENU).click(ACTS.len() - 1, cx));
    desk.pass(RESTED);
    is_the_card(&desk.copied_picture().unwrap());
}

#[gpui_kit::test]
fn the_palette_copies_the_picture_also_when_everything_was_seen(cx: &mut TestAppContext) {
    let Night { mut desk, tasks } = a_night_in_two_projects(cx);
    let before = desk.numbers();
    let seen = tasks.into_iter().filter(|task| task.step.is_over());
    let seen = seen.map(|mut task| {
        task.seen_at = Some(time::now());
        BusEvent::QueueTask(Arc::new(task))
    });
    desk.hears(seen.collect());
    desk.pass(RESTED);
    assert_eq!(desk.numbers(), before);
    let shell = desk.shell.clone();
    desk.cx
        .update(|window, cx| crate::shortcuts::bind(&shell, window, cx));
    desk.cx
        .update(|window, cx| window.dispatch_action(Box::new(CopyNightPicture), cx));
    desk.pass(RESTED);
    is_the_card(&desk.copied_picture().unwrap());
}

#[gpui_kit::test]
fn a_night_without_a_finished_task_offers_no_picture(cx: &mut TestAppContext) {
    let start = time::now();
    let mut desk = desk(cx);
    assert_eq!(desk.numbers(), None, "no queue, no picture");
    let mut ready = desk.session("Rate limits", AgentStatus::ReadyForReview);
    ready.diff.files = 1;
    ready.rested_at = Some(start + TimeDelta::minutes(20));
    time::hold(start + TimeDelta::minutes(200));
    desk.sleeps_and_returns(start, vec![told(&ready), edited(&ready)]);
    assert_eq!(desk.numbers(), None, "a session is no task of the queue");
    let menu = desk.menu();
    assert!(menu.contains(&"Copy summary".to_owned()), "{menu:?}");
    assert!(!menu.contains(&"Copy picture".to_owned()), "{menu:?}");
}

#[gpui_kit::test]
fn a_night_in_which_everything_failed_offers_no_picture(cx: &mut TestAppContext) {
    let Night { mut desk, tasks } = a_night_in_two_projects(cx);
    let failed = tasks.into_iter().map(|mut task| {
        if task.step == QueueStep::Done {
            task.step = QueueStep::Failed;
        }
        BusEvent::QueueTask(Arc::new(task))
    });
    desk.hears(failed.collect());
    desk.pass(RESTED);
    assert_eq!(desk.numbers(), None);
    let menu = desk.menu();
    assert!(!menu.contains(&"Copy picture".to_owned()), "{menu:?}");
}
