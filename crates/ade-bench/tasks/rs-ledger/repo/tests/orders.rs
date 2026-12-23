use ledger::{read, Date};

fn due(order: &str, from: &str, to: &str) -> Vec<String> {
    let text = format!("account | A | 2024-01-01 | Holder\norder | A | {order} | -10.00 | Order\n");
    let accounts = read(&text).unwrap();
    let (from, to) = (Date::parse(from).unwrap(), Date::parse(to).unwrap());
    accounts[0].orders()[0]
        .due_between(from, to)
        .into_iter()
        .map(|date| date.to_string())
        .collect()
}

#[test]
fn a_monthly_order_is_due_every_month() {
    assert_eq!(
        due("2024-01-15 | monthly", "2024-01-01", "2024-03-31"),
        ["2024-01-15", "2024-02-15", "2024-03-15"]
    );
}

#[test]
fn a_quarterly_order_is_due_every_third_month() {
    assert_eq!(
        due("2024-01-05 | quarterly", "2024-04-05", "2024-10-05"),
        ["2024-04-05", "2024-07-05", "2024-10-05"]
    );
}

#[test]
fn a_yearly_order_is_due_every_twelfth_month() {
    assert_eq!(
        due("2024-03-10 | yearly", "2024-01-01", "2026-12-31"),
        ["2024-03-10", "2025-03-10", "2026-03-10"]
    );
}

#[test]
fn an_order_pays_on_the_day_of_its_end() {
    assert_eq!(
        due(
            "2024-01-20..2024-03-20 | monthly",
            "2024-02-01",
            "2024-12-31"
        ),
        ["2024-02-20", "2024-03-20"]
    );
}
