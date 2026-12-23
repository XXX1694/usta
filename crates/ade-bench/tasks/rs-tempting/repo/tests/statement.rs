use housecosts::{read, Book, BookError, Money, Statement};

fn house(records: &str) -> Book {
    read(&format!("flat | A | 40 | 1\nflat | B | 60 | 1\n{records}")).unwrap()
}

fn prepayment(total: &str) -> String {
    let book = house(&format!("bill | Heating | flat | {total}\n"));
    let statement = Statement::of(&book, "A").unwrap();
    assert_eq!(
        statement.total + statement.total,
        Money::parse(total).unwrap()
    );
    statement.prepayment.to_string()
}

#[test]
fn a_statement_lists_costs_payments_and_what_is_due() {
    let book = house(
        "bill | Heating | area | 1500.00\n\
         bill | Water | persons | 420.00\n\
         bill | Stairs | flat | 780.00\n\
         bill | Lamp | flat | 20.00\n\
         reverse | 4\n\
         paid | A | 600.00\n\
         paid | A | 640.00\n",
    );
    assert_eq!(
        Statement::of(&book, "A").unwrap().to_string(),
        "\
Flat A
Costs by area             600.00
Costs by persons          210.00
Costs by flat             390.00
Total                    1200.00
Paid                     1240.00
Due                       -40.00
New prepayment            100.00
"
    );
}

#[test]
fn the_new_prepayment_is_a_whole_number_of_euros() {
    assert_eq!(prepayment("2400.00"), "100.00");
    assert_eq!(prepayment("2400.02"), "101.00");
    assert_eq!(prepayment("0.02"), "1.00");
    assert_eq!(prepayment("-300.00"), "0.00");
}

#[test]
fn there_is_no_statement_for_an_unknown_flat() {
    assert_eq!(
        Statement::of(&house(""), "Z").unwrap_err(),
        BookError::UnknownFlat
    );
}
