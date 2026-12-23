use ledger::{read, statements, Date};

#[test]
fn the_household_account_closes_on_the_balances_of_the_bank() {
    let accounts = read(include_str!("data/household.txt")).unwrap();
    let closings: Vec<String> = statements(&accounts[0], Date::new(2024, 6, 30).unwrap())
        .iter()
        .map(|statement| statement.closing.to_string())
        .collect();
    assert_eq!(
        closings,
        ["306.75", "1,575.70", "1,186.51", "-399.25", "597.20", "711.72", "704.90", "-670.21",]
    );
}
