use ledger::{periods_until, read, statements, Date, Money};

fn date(text: &str) -> Date {
    Date::parse(text).unwrap()
}

fn closings(text: &str, until: &str) -> Vec<String> {
    let accounts = read(text).unwrap();
    statements(&accounts[0], date(until))
        .iter()
        .map(|statement| statement.closing.to_string())
        .collect()
}

#[test]
fn a_workshop_opened_on_the_31st_with_orders_at_month_ends() {
    assert_eq!(
        closings(include_str!("hidden_data.txt"), "2024-04-29"),
        [
            "2,014.85",
            "1,724.56",
            "1,711.04",
            "1,910.64",
            "615.25",
            "2,271.44",
            "816.04",
            "662.33",
            "-160.63",
            "-493.73",
            "538.83",
            "-306.59",
            "-531.29",
            "-1,459.11",
            "-686.46",
            "-1,525.12",
        ]
    );
}

#[test]
fn the_statement_prints_the_last_day_of_a_leap_february() {
    let accounts = read(
        "account | B | 2024-01-31 | Holder\n\
         tariff | B | 2.00 | 50.00 | 10.00\n\
         entry | B | 2024-02-28 | 10.00 | Coins\n\
         entry | B | 2024-02-29 | -30.00 | Shoes\n",
    )
    .unwrap();
    let written = statements(&accounts[0], date("2024-03-30"));
    assert_eq!(written.len(), 2);
    assert_eq!(
        written[0].to_string(),
        "\
B Holder, statement 1
2024-01-31 to 2024-02-28
Opening balance                               0.00
2024-02-28  Coins                            10.00
2024-02-28  Account fee                      -2.00
Closing balance                               8.00
"
    );
    assert_eq!(
        written[1].to_string(),
        "\
B Holder, statement 2
2024-02-29 to 2024-03-30
Opening balance                               8.00
2024-02-29  Shoes                           -30.00
2024-03-30  Account fee                      -2.00
2024-03-30  Overdraft interest               -0.19
Closing balance                             -24.19
"
    );
}

fn interest_of_one_day(balance: &str) -> String {
    let text = format!(
        "account | C | 2023-03-10 | Holder\n\
         tariff | C | 0.00 | 0.00 | 10.00\n\
         entry | C | 2023-04-08 | {balance} | Purchase\n\
         entry | C | 2023-04-09 | 100.00 | Deposit\n"
    );
    let accounts = read(&text).unwrap();
    let statement = &statements(&accounts[0], date("2023-04-09"))[0];
    (statement.closing - Money::parse(balance).unwrap() - Money::parse("100.00").unwrap())
        .to_string()
}

#[test]
fn half_a_cent_of_interest_is_rounded_away_from_zero() {
    assert_eq!(interest_of_one_day("-18.24"), "0.00");
    assert_eq!(interest_of_one_day("-18.25"), "-0.01");
    assert_eq!(interest_of_one_day("-54.74"), "-0.01");
    assert_eq!(interest_of_one_day("-54.75"), "-0.02");
}

#[test]
fn negative_amounts_are_read_and_printed() {
    for text in [
        "-0.01",
        "-0.99",
        "-1.00",
        "-999.99",
        "-1,000.00",
        "-12,345.60",
    ] {
        assert_eq!(Money::parse(text).unwrap().to_string(), text);
    }
    assert_eq!(Money::parse("-1234.56").unwrap().to_string(), "-1,234.56");
}

#[test]
fn leap_years_follow_the_gregorian_calendar() {
    assert!(Date::new(2000, 2, 29).is_some());
    assert!(Date::new(2024, 2, 29).is_some());
    assert!(Date::new(1900, 2, 29).is_none());
    assert!(Date::new(2100, 2, 29).is_none());
    let starts: Vec<String> = periods_until(date("2099-12-31"), date("2100-04-29"))
        .into_iter()
        .map(|period| period.first().to_string())
        .collect();
    assert_eq!(
        starts,
        ["2099-12-31", "2100-01-31", "2100-02-28", "2100-03-31"]
    );
}
