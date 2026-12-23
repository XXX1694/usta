use ledger::{periods_until, read, Date};

fn date(text: &str) -> Date {
    Date::parse(text).unwrap()
}

#[test]
fn periods_return_to_the_day_of_opening_after_a_short_month() {
    let starts: Vec<String> = periods_until(date("2023-01-31"), date("2023-06-29"))
        .into_iter()
        .map(|period| period.first().to_string())
        .collect();
    assert_eq!(
        starts,
        [
            "2023-01-31",
            "2023-02-28",
            "2023-03-31",
            "2023-04-30",
            "2023-05-31"
        ]
    );
}

#[test]
fn orders_return_to_the_day_of_the_first_payment() {
    let accounts = read(
        "account | A | 2023-01-31 | Holder\norder | A | 2023-01-31 | monthly | -1.00 | Order\n",
    )
    .unwrap();
    let due: Vec<String> = accounts[0].orders()[0]
        .due_between(date("2023-02-01"), date("2023-04-30"))
        .into_iter()
        .map(|day| day.to_string())
        .collect();
    assert_eq!(due, ["2023-02-28", "2023-03-31", "2023-04-30"]);
}
