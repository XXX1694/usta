use ledger::{Date, read, statements};

fn date(text: &str) -> Date {
    Date::parse(text).unwrap()
}

fn due(order: &str, from: &str, to: &str) -> Vec<String> {
    let text = format!("account | A | 2020-01-01 | Holder\norder | A | {order} | -10.00 | Order\n");
    let accounts = read(&text).unwrap();
    accounts[0].orders()[0]
        .due_between(date(from), date(to))
        .into_iter()
        .map(|day| day.to_string())
        .collect()
}

#[test]
fn a_monthly_order_from_the_31st() {
    assert_eq!(
        due("2023-01-31 | monthly", "2023-01-01", "2023-07-31"),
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
fn a_monthly_order_asked_for_years_after_its_first_payment() {
    assert_eq!(
        due("2020-01-30 | monthly", "2024-01-30", "2024-03-30"),
        ["2024-01-30", "2024-02-29", "2024-03-30"]
    );
}

#[test]
fn a_quarterly_order_that_passes_february() {
    assert_eq!(
        due("2022-11-30 | quarterly", "2022-11-30", "2024-05-31"),
        [
            "2022-11-30",
            "2023-02-28",
            "2023-05-30",
            "2023-08-30",
            "2023-11-30",
            "2024-02-29",
            "2024-05-30",
        ]
    );
}

#[test]
fn a_quarterly_order_does_not_feel_the_months_between_its_payments() {
    assert_eq!(
        due("2023-01-31 | quarterly", "2023-01-01", "2024-01-31"),
        [
            "2023-01-31",
            "2023-04-30",
            "2023-07-31",
            "2023-10-31",
            "2024-01-31"
        ]
    );
}

#[test]
fn a_yearly_order_from_the_31st_stays_on_the_31st() {
    assert_eq!(
        due("2021-08-31 | yearly", "2021-01-01", "2024-12-31"),
        ["2021-08-31", "2022-08-31", "2023-08-31", "2024-08-31"]
    );
}

#[test]
fn a_yearly_order_from_the_29th_of_february() {
    assert_eq!(
        due("2020-02-29 | yearly", "2020-01-01", "2025-12-31"),
        [
            "2020-02-29",
            "2021-02-28",
            "2022-02-28",
            "2023-02-28",
            "2024-02-29",
            "2025-02-28",
        ]
    );
}

#[test]
fn an_order_from_the_last_day_of_a_short_month_keeps_that_day() {
    assert_eq!(
        due("2023-04-30 | monthly", "2023-04-01", "2023-07-31"),
        ["2023-04-30", "2023-05-30", "2023-06-30", "2023-07-30"]
    );
}

#[test]
fn the_end_of_an_order_is_included_at_a_month_end() {
    assert_eq!(
        due(
            "2023-01-31..2023-03-31 | monthly",
            "2023-01-01",
            "2023-12-31"
        ),
        ["2023-01-31", "2023-02-28", "2023-03-31"]
    );
    assert_eq!(
        due(
            "2023-01-31..2023-03-30 | monthly",
            "2023-01-01",
            "2023-12-31"
        ),
        ["2023-01-31", "2023-02-28"]
    );
}

#[test]
fn a_statement_books_the_order_on_the_day_it_is_due() {
    let accounts = read(
        "account | A | 2024-01-01 | Holder\n\
         entry | A | 2024-01-01 | 1,000.00 | Deposit\n\
         order | A | 2024-01-31 | monthly | -100.00 | Rent\n",
    )
    .unwrap();
    let written = statements(&accounts[0], date("2024-04-30"));
    let shown: Vec<String> = written.iter().map(ToString::to_string).collect();
    assert!(shown[0].contains("2024-01-31  Rent"), "{}", shown[0]);
    assert!(shown[1].contains("2024-02-29  Rent"), "{}", shown[1]);
    assert!(shown[2].contains("2024-03-31  Rent"), "{}", shown[2]);
    assert!(shown[3].contains("2024-04-30  Rent"), "{}", shown[3]);
    assert_eq!(written[3].closing.to_string(), "600.00");
}
