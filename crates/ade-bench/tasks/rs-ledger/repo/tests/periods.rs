use ledger::{periods_until, Date};

fn date(text: &str) -> Date {
    Date::parse(text).unwrap()
}

fn listed(opened: &str, until: &str) -> Vec<String> {
    periods_until(date(opened), date(until))
        .into_iter()
        .map(|period| format!("{} {}", period.first(), period.last()))
        .collect()
}

#[test]
fn a_period_lasts_one_month() {
    assert_eq!(
        listed("2023-11-15", "2024-02-14"),
        [
            "2023-11-15 2023-12-14",
            "2023-12-15 2024-01-14",
            "2024-01-15 2024-02-14",
        ]
    );
}

#[test]
fn a_period_that_has_not_ended_is_not_listed() {
    assert_eq!(listed("2024-03-01", "2024-03-30"), Vec::<String>::new());
    assert_eq!(
        listed("2024-03-01", "2024-03-31"),
        ["2024-03-01 2024-03-31"]
    );
}
