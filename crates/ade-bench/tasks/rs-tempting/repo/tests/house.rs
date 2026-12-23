use housecosts::{read, Book, Money, Statement};

fn house() -> Book {
    read(include_str!("data/house.txt")).unwrap()
}

#[test]
fn every_posting_adds_up_to_its_bill() {
    for posting in house().postings() {
        let booked: Money = posting.lines.iter().map(|line| line.amount).sum();
        assert_eq!(booked, posting.amount, "{posting}");
    }
}

#[test]
fn half_a_year_is_booked_to_the_cent() {
    let book = house();
    let totals: Vec<String> = ["A", "B", "C", "D", "E"]
        .into_iter()
        .map(|flat| format!("{flat} {}", book.total(flat)))
        .collect();
    assert_eq!(
        totals,
        [
            "A 783.22",
            "B 810.95",
            "C 1177.13",
            "D 1341.74",
            "E 1617.13"
        ]
    );
    assert_eq!(
        book.postings()[15].to_string(),
        "16 Water March: A 8.92 B 17.84 C 17.86 D 35.70 E 26.77"
    );
}

#[test]
fn the_statement_of_flat_b() {
    assert_eq!(
        Statement::of(&house(), "B").unwrap().to_string(),
        "\
Flat B
Costs by area             549.31
Costs by persons          118.53
Costs by flat             143.11
Total                     810.95
Paid                      750.00
Due                        60.95
New prepayment             68.00
"
    );
}
