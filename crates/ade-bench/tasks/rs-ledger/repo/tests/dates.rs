use ledger::Date;

#[test]
fn only_days_of_the_calendar_are_dates() {
    for text in ["2024-02-29", "2023-12-31", "2000-02-29"] {
        assert_eq!(Date::parse(text).unwrap().to_string(), text);
    }
    for text in [
        "2023-02-29",
        "2024-04-31",
        "2024-13-01",
        "2024-00-10",
        "2024-1-05",
        "24-01-05",
    ] {
        assert_eq!(Date::parse(text), None, "{text:?}");
    }
}

#[test]
fn days_follow_each_other_over_the_end_of_a_month() {
    let last_of_february = Date::new(2024, 2, 29).unwrap();
    let first_of_march = Date::new(2024, 3, 1).unwrap();
    assert_eq!(last_of_february.next_day(), first_of_march);
    assert_eq!(first_of_march.previous_day(), last_of_february);
    let new_year = Date::new(2024, 1, 1).unwrap();
    assert_eq!(new_year.previous_day().next_day(), new_year);
}
