use ledger::{read, statements, Date, Statement};

const TEXT: &str = "
account | S-1 | 2024-01-10 | Ilse Brandt
tariff  | S-1 | 3.00 | 500.00 | 12.00
order   | S-1 | 2024-01-20 | monthly | -300.00 | Rent
entry   | S-1 | 2024-01-10 | 900.00 | Deposit
entry   | S-1 | 2024-02-20 | -500.00 | Repair
entry   | S-1 | 2024-02-25 | 1,000.00 | Salary
";

fn written(until: &str) -> Vec<Statement> {
    let accounts = read(TEXT).unwrap();
    statements(&accounts[0], Date::parse(until).unwrap())
}

#[test]
fn the_fee_is_waived_above_the_free_limit() {
    let first = &written("2024-02-09")[0];
    assert_eq!(first.lines.len(), 2);
    assert_eq!(first.closing.to_string(), "600.00");
}

#[test]
fn fee_and_interest_are_booked_on_the_last_day() {
    let second = &written("2024-03-09")[1];
    assert_eq!(second.number, 2);
    assert_eq!(
        second.to_string(),
        "\
S-1 Ilse Brandt, statement 2
2024-02-10 to 2024-03-09
Opening balance                             600.00
2024-02-20  Repair                         -500.00
2024-02-20  Rent                           -300.00
2024-02-25  Salary                        1,000.00
2024-03-09  Account fee                      -3.00
2024-03-09  Overdraft interest               -0.33
Closing balance                             796.67
"
    );
}

#[test]
fn credits_and_debits_add_up_to_the_change_of_the_balance() {
    for statement in written("2024-06-09") {
        assert_eq!(
            statement.opening + statement.credits() + statement.debits(),
            statement.closing
        );
    }
}
