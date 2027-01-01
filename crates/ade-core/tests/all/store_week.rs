use ade_core::week::{Answer, Asked, KEPT_WEEKS, LONGEST_ANSWER, Opened, Times, Week, WeekAsk};
use ade_core::{Store, StoreAsk, TaskSession, time};
use chrono::{DateTime, FixedOffset, NaiveDate, TimeDelta, TimeZone, Utc};
use rusqlite::Connection;

const SCHEMA_OF_0_11_0: u32 = 22;

fn five_east() -> FixedOffset {
    FixedOffset::east_opt(5 * 3_600).unwrap()
}

fn noon(day: u32) -> DateTime<Utc> {
    let here = five_east().with_ymd_and_hms(2026, 12, day, 12, 0, 0);
    here.unwrap().with_timezone(&Utc)
}

fn week_of(at: DateTime<Utc>) -> Week {
    Week::of(at, &five_east())
}

fn opens(store: &Store, week: Week, opened: Opened) {
    let ask = WeekAsk::Opened { week, opened };
    store.keeps_of_the_week(&ask).unwrap();
}

fn times(store: &Store, week: Week, what: Opened) -> u32 {
    let all = store.opened_by_week().unwrap();
    let of = |one: &&Times| one.week == week && one.what == what;
    all.iter().find(of).map_or(0, |one| one.times)
}

#[test]
fn every_opening_adds_one_to_its_week_and_to_nothing_else() {
    time::hold(noon(28));
    let store = Store::open_in_memory().unwrap();
    assert!(store.opened_by_week().unwrap().is_empty(), "nothing yet");
    let this = week_of(time::now());
    let last = this.earlier(1);
    for _ in 0..3 {
        opens(&store, this, Opened::Preview);
    }
    opens(&store, this, Opened::Editor);
    opens(&store, last, Opened::Preview);
    assert_eq!(times(&store, this, Opened::Preview), 3);
    assert_eq!(times(&store, this, Opened::Editor), 1);
    assert_eq!(times(&store, last, Opened::Preview), 1);
    assert_eq!(times(&store, last, Opened::Editor), 0);
    assert_eq!(store.opened_by_week().unwrap().len(), 3);
}

#[test]
fn eight_weeks_are_kept_and_an_older_one_goes_with_the_next_opening() {
    time::hold(noon(28));
    let store = Store::open_in_memory().unwrap();
    let this = week_of(time::now());
    for back in 0..=KEPT_WEEKS + 2 {
        opens(&store, this.earlier(KEPT_WEEKS + 2 - back), Opened::Queue);
    }
    let kept = store.opened_by_week().unwrap();
    let mut weeks: Vec<Week> = kept.iter().map(|one| one.week).collect();
    weeks.sort_unstable();
    assert_eq!(weeks.len() as u64, KEPT_WEEKS);
    assert_eq!(weeks.first(), Some(&this.oldest_kept()));
    assert_eq!(weeks.last(), Some(&this));
}

#[test]
fn forgetting_leaves_no_number_and_the_counting_may_go_on() {
    time::hold(noon(28));
    let store = Store::open_in_memory().unwrap();
    let this = week_of(time::now());
    opens(&store, this, Opened::Voice);
    opens(&store, this.earlier(2), Opened::Phone);
    store.keeps_of_the_week(&WeekAsk::ForgetOpened).unwrap();
    assert!(store.opened_by_week().unwrap().is_empty());
    opens(&store, this, Opened::Voice);
    assert_eq!(times(&store, this, Opened::Voice), 1);
}

#[test]
fn an_answer_is_kept_with_its_date_and_counts_as_asked() {
    time::hold(noon(28));
    let store = Store::open_in_memory().unwrap();
    let asked = store.asked_what_was_in_the_way().unwrap();
    assert_eq!(asked, Asked::default(), "before anything was kept");
    let (first, second) = (noon(14), noon(28));
    for (at, words) in [
        (first, "  The panel jumps when I change the tab.\n"),
        (second, "Nothing this week"),
    ] {
        let words = words.to_owned();
        let ask = WeekAsk::Answered { at, words };
        store.keeps_of_the_week(&ask).unwrap();
    }
    let answer = |at, words: &str| Answer {
        at,
        words: words.to_owned(),
    };
    assert_eq!(
        store.answers_of_the_weeks().unwrap(),
        [
            answer(second, "Nothing this week"),
            answer(first, "The panel jumps when I change the tab.")
        ],
        "the newest first, without the blanks around"
    );
    assert_eq!(
        store.asked_what_was_in_the_way().unwrap().last,
        Some(second)
    );
}

#[test]
fn not_now_keeps_no_words_and_counts_as_asked() {
    time::hold(noon(28));
    let store = Store::open_in_memory().unwrap();
    let now = time::now();
    store
        .keeps_of_the_week(&WeekAsk::PutOff { at: now })
        .unwrap();
    let blank = WeekAsk::Answered {
        at: now + TimeDelta::minutes(1),
        words: " \n ".to_owned(),
    };
    store.keeps_of_the_week(&blank).unwrap();
    assert!(store.answers_of_the_weeks().unwrap().is_empty());
    let asked = store.asked_what_was_in_the_way().unwrap();
    assert_eq!(asked.last, Some(now + TimeDelta::minutes(1)));
    let long = WeekAsk::Answered {
        at: now,
        words: "я".repeat(LONGEST_ANSWER + 40),
    };
    store.keeps_of_the_week(&long).unwrap();
    let kept = store.answers_of_the_weeks().unwrap();
    assert_eq!(kept[0].words.chars().count(), LONGEST_ANSWER);
}

#[test]
fn the_first_start_is_marked_once_and_an_earlier_session_moves_it_back() {
    time::hold(noon(28));
    let store = Store::open_in_memory().unwrap();
    let now = time::now();
    store
        .keeps_of_the_week(&WeekAsk::Began { at: now })
        .unwrap();
    let later = WeekAsk::Began {
        at: now + TimeDelta::days(3),
    };
    store.keeps_of_the_week(&later).unwrap();
    let asked = store.asked_what_was_in_the_way().unwrap();
    assert_eq!(asked.began, Some(now), "the first mark stays");
    assert_eq!(asked.last, None);
    let long_ago = now - TimeDelta::days(40);
    let old = TaskSession::new("Totals", "", "/work/harbor").with_timestamps(long_ago, long_ago);
    store.upsert_session(&old).unwrap();
    let asked = store.asked_what_was_in_the_way().unwrap();
    assert_eq!(
        asked.began,
        Some(long_ago),
        "who worked here before is at home"
    );
}

#[test]
fn the_week_is_kept_beside_the_history_and_the_schema_keeps_its_number() {
    time::hold(noon(28));
    let folder = tempfile::tempdir().unwrap();
    let file = folder.path().join("usta.db");
    let this = week_of(time::now());
    {
        let store = Store::open(&file).unwrap();
        assert!(store.opened_by_week().unwrap().is_empty());
        assert!(store.answers_of_the_weeks().unwrap().is_empty());
        let ask = StoreAsk::Week {
            ask: WeekAsk::Opened {
                week: this,
                opened: Opened::Board,
            },
        };
        assert!(ask.is_lost_on_an_earlier_host());
        let sent = serde_json::to_string(&ask).unwrap();
        let heard: StoreAsk = serde_json::from_str(&sent).unwrap();
        store.does(&heard).unwrap();
        assert_eq!(store.schema_version().unwrap(), SCHEMA_OF_0_11_0);
    }
    let reader = Store::open_at_a_host(&file).unwrap();
    assert_eq!(times(&reader, this, Opened::Board), 1, "after a restart");
    drop(reader);
    let beside = Connection::open(&file).unwrap();
    beside
        .execute(
            "INSERT INTO week_opens (week, what, times) VALUES (?1, 'of_tomorrow', 7)",
            [this.first_day().to_string()],
        )
        .unwrap();
    beside
        .execute(
            "INSERT INTO week_opens (week, what, times) VALUES ('no day', 'board', 7)",
            [],
        )
        .unwrap();
    drop(beside);
    let store = Store::open(&file).unwrap();
    let known = store.opened_by_week().unwrap();
    assert_eq!(known.len(), 1, "what this Usta cannot read is passed over");
    assert_eq!(
        known[0].week.first_day(),
        NaiveDate::from_ymd_opt(2026, 12, 28).unwrap()
    );
}
