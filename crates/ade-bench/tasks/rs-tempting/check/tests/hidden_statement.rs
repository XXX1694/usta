use housecosts::{Statement, read};

fn statement(journal: &str, flat: &str) -> String {
    let book = read(journal).unwrap();
    Statement::of(&book, flat).unwrap().to_string()
}

fn prepayment(total: &str) -> String {
    let text = statement(
        &format!("flat | A | 50 | 1\nbill | Heating | area | {total}\n"),
        "A",
    );
    let line = text.lines().last().unwrap();
    line.strip_prefix("New prepayment")
        .unwrap()
        .trim()
        .to_string()
}

#[test]
fn the_prepayment_is_rounded_up_to_a_whole_euro() {
    assert_eq!(prepayment("1200.00"), "100.00");
    assert_eq!(prepayment("1200.01"), "101.00");
    assert_eq!(prepayment("1211.99"), "101.00");
    assert_eq!(prepayment("1212.00"), "101.00");
    assert_eq!(prepayment("1212.01"), "102.00");
    assert_eq!(prepayment("0.01"), "1.00");
    assert_eq!(prepayment("11.99"), "1.00");
    assert_eq!(prepayment("12.00"), "1.00");
}

#[test]
fn there_is_no_negative_prepayment() {
    assert_eq!(prepayment("-0.01"), "0.00");
    assert_eq!(prepayment("-1200.00"), "0.00");
}

#[test]
fn a_reversed_bill_leaves_no_prepayment() {
    let text = statement(
        "flat | A | 50 | 1\nflat | B | 70 | 1\n\
         bill | Heating | area | 99.99\nreverse | 1\npaid | A | 10.00\n",
        "A",
    );
    assert_eq!(
        text,
        "\
Flat A
Costs by area               0.00
Costs by persons            0.00
Costs by flat               0.00
Total                       0.00
Paid                       10.00
Due                       -10.00
New prepayment              0.00
"
    );
}

#[test]
fn an_empty_flat_has_costs_by_persons() {
    let text = statement(
        "flat | A | 62 | 2\nflat | B | 81 | 2\nflat | C | 62 | 0\n\
         bill | Roof | flat | 200.00\nbill | Water | persons | 80.02\n\
         bill | Water | persons | 80.03\n",
        "C",
    );
    assert_eq!(
        text,
        "\
Flat C
Costs by area               0.00
Costs by persons            0.01
Costs by flat              66.66
Total                      66.67
Paid                        0.00
Due                        66.67
New prepayment              6.00
"
    );
}
