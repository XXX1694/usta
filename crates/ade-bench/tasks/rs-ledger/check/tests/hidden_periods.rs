use ledger::{Date, periods_until};

fn date(text: &str) -> Date {
    Date::parse(text).unwrap()
}

fn starts(opened: &str, until: &str) -> Vec<String> {
    periods_until(date(opened), date(until))
        .into_iter()
        .map(|period| period.first().to_string())
        .collect()
}

fn length_of(year: i32, month: u32) -> u32 {
    (28..=31)
        .rev()
        .find(|day| Date::new(year, month, *day).is_some())
        .unwrap()
}

#[test]
fn an_account_opened_on_the_31st_in_a_common_year() {
    assert_eq!(
        starts("2023-01-31", "2023-08-30"),
        [
            "2023-01-31",
            "2023-02-28",
            "2023-03-31",
            "2023-04-30",
            "2023-05-31",
            "2023-06-30",
            "2023-07-31",
        ]
    );
}

#[test]
fn an_account_opened_on_the_30th_meets_a_leap_february() {
    assert_eq!(
        starts("2023-12-30", "2024-04-29"),
        ["2023-12-30", "2024-01-30", "2024-02-29", "2024-03-30"]
    );
}

#[test]
fn an_account_opened_on_the_29th_of_february() {
    let all = starts("2024-02-29", "2028-03-28");
    assert_eq!(all[1], "2024-03-29");
    assert_eq!(all[11], "2025-01-29");
    assert_eq!(all[12], "2025-02-28");
    assert_eq!(all[13], "2025-03-29");
    assert_eq!(all[48], "2028-02-29");
    assert_eq!(all.len(), 49);
}

#[test]
fn an_account_opened_on_the_last_day_of_a_short_month_keeps_that_day() {
    assert_eq!(
        starts("2024-04-30", "2024-08-29"),
        ["2024-04-30", "2024-05-30", "2024-06-30", "2024-07-30"]
    );
    assert_eq!(
        starts("2023-02-28", "2023-05-27"),
        ["2023-02-28", "2023-03-28", "2023-04-28"]
    );
}

#[test]
fn a_period_ends_on_the_day_before_the_next_one() {
    let ends: Vec<String> = periods_until(date("2023-12-31"), date("2024-05-30"))
        .into_iter()
        .map(|period| period.last().to_string())
        .collect();
    assert_eq!(
        ends,
        [
            "2024-01-30",
            "2024-02-28",
            "2024-03-30",
            "2024-04-29",
            "2024-05-30"
        ]
    );
}

#[test]
fn every_day_of_opening_gives_periods_without_gaps_for_six_years() {
    let mut opened = date("2023-01-01");
    while opened < date("2024-03-05") {
        let (mut year, mut month) = (opened.year(), opened.month());
        let mut expected = opened;
        let periods = periods_until(opened, date("2030-01-15"));
        assert!(periods.len() >= 69, "{opened}");
        for period in periods {
            assert_eq!(period.first(), expected, "opened on {opened}");
            (year, month) = if month == 12 {
                (year + 1, 1)
            } else {
                (year, month + 1)
            };
            let day = opened.day().min(length_of(year, month));
            expected = Date::new(year, month, day).unwrap();
            assert_eq!(period.last().next_day(), expected, "opened on {opened}");
        }
        opened = opened.next_day();
    }
}
