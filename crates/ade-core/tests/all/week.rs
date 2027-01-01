use std::fs;
use std::io::{self, Write};
use std::path::Path;
use std::sync::{Arc, Mutex};

use ade_core::week::{ASKS_EVERY, Answer, Asked, Opened, Times, Week, WeekAsk, by_week};
use ade_core::{StoreAsk, time};
use chrono::{DateTime, FixedOffset, NaiveDate, TimeDelta, TimeZone, Utc};
use tracing_subscriber::fmt::MakeWriter;

use crate::source::{self, Kind};

const KEPT_HERE: [&str; 4] = [
    "src/week.rs",
    "src/night.rs",
    "src/store/week.rs",
    "src/store/week/forgets.rs",
];
const WAYS_OUT: [&str; 10] = [
    "net",
    "Command",
    "Program",
    "process",
    "TcpStream",
    "UdpSocket",
    "UnixStream",
    "curl",
    "http",
    "https",
];

fn five_east() -> FixedOffset {
    FixedOffset::east_opt(5 * 3_600).unwrap()
}

fn at(day: u32, hour: u32, minute: u32) -> DateTime<Utc> {
    let here = five_east().with_ymd_and_hms(2026, 12, day, hour, minute, 0);
    here.unwrap().with_timezone(&Utc)
}

fn december(day: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(2026, 12, day).unwrap()
}

fn at_home_since(began: DateTime<Utc>) -> Asked {
    Asked {
        began: Some(began),
        last: None,
    }
}

#[test]
fn a_week_begins_on_monday_where_the_person_is() {
    let sunday_night = at(27, 23, 30);
    assert_eq!(
        Week::of(sunday_night, &five_east()).first_day(),
        december(21)
    );
    assert_eq!(
        Week::of(sunday_night, &five_east()).last_day(),
        december(27)
    );
    let an_hour_later = sunday_night + TimeDelta::hours(1);
    assert_eq!(
        Week::of(an_hour_later, &five_east()).first_day(),
        december(28)
    );
    assert_eq!(
        Week::of(an_hour_later, &Utc).first_day(),
        december(21),
        "in London it is still Sunday"
    );
    assert_eq!(Week::holding(december(23)), Week::holding(december(21)));
    let this = Week::holding(december(28));
    assert_eq!(this.earlier(1).first_day(), december(21));
    assert_eq!(this.oldest_kept(), this.earlier(7), "eight weeks are kept");
}

#[test]
fn the_weeks_stand_newest_first_and_the_most_opened_leads_each() {
    let (this, last) = (Week::holding(december(28)), Week::holding(december(21)));
    let counted = |week, what, times| Times { week, what, times };
    let all = [
        counted(last, Opened::Phone, 1),
        counted(this, Opened::Preview, 4),
        counted(this, Opened::Editor, 12),
        counted(this, Opened::Queue, 4),
        counted(last, Opened::Editor, 30),
    ];
    assert_eq!(
        by_week(&all, this),
        [
            (
                this,
                vec![
                    (Opened::Editor, 12),
                    (Opened::Queue, 4),
                    (Opened::Preview, 4)
                ]
            ),
            (last, vec![(Opened::Editor, 30), (Opened::Phone, 1)]),
        ]
    );
    assert!(by_week(&[], this).is_empty());
}

#[test]
fn a_week_older_than_the_eight_is_not_told_whoever_left_it_in_the_file() {
    let this = Week::holding(december(28));
    let counted = |week, what, times| Times { week, what, times };
    let all = [
        counted(this.earlier(8), Opened::Editor, 30),
        counted(this.oldest_kept(), Opened::Phone, 1),
        counted(this, Opened::Preview, 4),
    ];
    let told: Vec<Week> = by_week(&all, this).into_iter().map(|one| one.0).collect();
    assert_eq!(told, [this, this.oldest_kept()]);
    assert!(by_week(&all[..1], this).is_empty());
}

#[test]
fn the_question_waits_out_the_first_week_after_the_first_start() {
    time::hold(at(28, 11, 0));
    let now = time::now();
    let new = at_home_since(now - ASKS_EVERY + TimeDelta::minutes(1));
    assert!(!new.is_due(now, &five_east(), false));
    let at_home = at_home_since(now - ASKS_EVERY);
    assert!(at_home.is_due(now, &five_east(), false));
    assert!(
        !Asked::default().is_due(now, &five_east(), false),
        "nobody knows when Usta began here"
    );
}

#[test]
fn the_question_comes_at_most_once_in_seven_days() {
    time::hold(at(28, 11, 0));
    let now = time::now();
    let long_here = now - TimeDelta::days(90);
    let asked = |ago: TimeDelta| Asked {
        began: Some(long_here),
        last: Some(now - ago),
    };
    assert!(!asked(TimeDelta::zero()).is_due(now, &five_east(), false));
    assert!(!asked(TimeDelta::days(6)).is_due(now, &five_east(), false));
    assert!(!asked(ASKS_EVERY - TimeDelta::seconds(1)).is_due(now, &five_east(), false));
    assert!(asked(ASKS_EVERY).is_due(now, &five_east(), false));
}

#[test]
fn the_question_never_comes_while_an_agent_works() {
    time::hold(at(28, 11, 0));
    let now = time::now();
    let long_here = at_home_since(now - TimeDelta::days(90));
    assert!(long_here.is_due(now, &five_east(), false));
    assert!(!long_here.is_due(now, &five_east(), true));
}

#[test]
fn the_question_never_comes_at_night() {
    let long_here = at_home_since(at(1, 9, 0));
    for (hour, minute) in [(23, 0), (23, 40), (0, 10), (3, 0), (6, 59)] {
        time::hold(at(28, hour, minute));
        let now = time::now();
        assert!(
            !long_here.is_due(now, &five_east(), false),
            "{hour}:{minute}"
        );
    }
    for (hour, minute) in [(7, 0), (11, 0), (18, 30), (22, 59)] {
        time::hold(at(28, hour, minute));
        let now = time::now();
        assert!(
            long_here.is_due(now, &five_east(), false),
            "{hour}:{minute}"
        );
    }
    time::hold(at(28, 11, 0));
    assert!(
        !long_here.is_due(time::now(), &Utc, false),
        "in London it is six in the morning"
    );
}

#[test]
fn what_is_kept_of_a_week_has_no_way_out_of_this_mac() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    for file in KEPT_HERE {
        let tokens = source::read(&root.join(file));
        let names = tokens.iter().filter(|token| token.kind == Kind::Name);
        let out: Vec<_> = names
            .filter(|token| WAYS_OUT.contains(&token.text.as_str()))
            .map(|token| format!("{file}:{}: {}", token.line, token.text))
            .collect();
        assert!(out.is_empty(), "{out:?}");
        assert!(tokens.len() > 50, "{file} was read");
    }
    let manifest = fs::read_to_string(root.join("Cargo.toml")).unwrap();
    for client in ["reqwest", "ureq", "hyper", "curl"] {
        assert!(!manifest.contains(client), "ade-core got {client}");
    }
}

#[derive(Clone, Default)]
struct Log(Arc<Mutex<Vec<u8>>>);

impl Write for Log {
    fn write(&mut self, told: &[u8]) -> io::Result<usize> {
        self.0.lock().unwrap().extend_from_slice(told);
        Ok(told.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

impl MakeWriter<'_> for Log {
    type Writer = Self;

    fn make_writer(&self) -> Self {
        self.clone()
    }
}

fn logged(tells: impl FnOnce()) -> String {
    let log = Log::default();
    let hears = tracing_subscriber::fmt()
        .with_writer(log.clone())
        .with_max_level(tracing::Level::TRACE)
        .with_ansi(false)
        .finish();
    tracing::subscriber::with_default(hears, tells);
    let told = log.0.lock().unwrap().clone();
    String::from_utf8(told).unwrap()
}

#[test]
fn an_ask_and_an_answer_tell_a_log_how_long_the_words_are_and_none_of_them() {
    const WORDS: &str = "Tabs jumped whenever Totals finished";
    let at = at(28, 12, 0);
    let words = || WORDS.into();
    let answer = Answer { at, words: words() };
    let ask = WeekAsk::Answered { at, words: words() };
    let asked = StoreAsk::Week { ask: ask.clone() };
    let every_ask = logged(|| tracing::debug!(?asked, ask = ?ask, "a store ask"));
    assert!(every_ask.contains("a store ask"), "the log is read");
    let told = [
        format!("{:?}", answer.words),
        format!("{answer:?}"),
        format!("{answer:#?}"),
        format!("{ask:?}"),
        format!("{asked:#?}"),
        every_ask,
    ];
    for told in told {
        for word in WORDS.split(' ') {
            assert!(!told.contains(word), "{word} stands in {told}");
        }
        let long = format!("letters: {}", WORDS.chars().count());
        assert!(told.contains(&long), "{told}");
    }
}
