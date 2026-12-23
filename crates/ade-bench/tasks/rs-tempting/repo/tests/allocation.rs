use housecosts::{read, Bill, Book, BookError, Key, Money};

const THREE_FLATS: &str = "
flat | A | 50 | 1
flat | B | 50 | 1
flat | C | 50 | 1
";

fn postings(journal: &str) -> Vec<String> {
    read(journal)
        .unwrap()
        .postings()
        .iter()
        .map(ToString::to_string)
        .collect()
}

#[test]
fn a_bill_that_divides_evenly_is_shared_by_its_key() {
    let shared = postings(
        "flat | A | 40 | 1\n\
         flat | B | 60 | 3\n\
         bill | Heating | area | 250.00\n\
         bill | Water | persons | 80.00\n\
         bill | Stairs | flat | 30.00\n",
    );
    assert_eq!(
        shared,
        [
            "1 Heating: A 100.00 B 150.00",
            "2 Water: A 20.00 B 60.00",
            "3 Stairs: A 15.00 B 15.00",
        ]
    );
}

#[test]
fn the_same_bill_is_shared_three_times() {
    let bill = "bill | Stairs | flat | 1.00\n";
    assert_eq!(
        postings(&format!("{THREE_FLATS}{bill}{bill}{bill}")),
        [
            "1 Stairs: A 0.34 B 0.33 C 0.33",
            "2 Stairs: A 0.33 B 0.34 C 0.33",
            "3 Stairs: A 0.33 B 0.33 C 0.34",
        ]
    );
}

#[test]
fn water_is_shared_by_persons_while_nobody_lives_in_flat_a() {
    let shared = postings(
        "flat | A | 62 | 0\n\
         flat | B | 62 | 2\n\
         flat | C | 81 | 2\n\
         bill | Chimney sweep | flat | 100.00\n\
         bill | Water | persons | 61.01\n",
    );
    assert_eq!(
        shared,
        [
            "1 Chimney sweep: A 33.34 B 33.33 C 33.33",
            "2 Water: A -0.01 B 30.51 C 30.51",
        ]
    );
}

#[test]
fn a_credit_note_is_shared_like_a_bill() {
    assert_eq!(
        postings(&format!(
            "{THREE_FLATS}bill | Refund of the insurance | area | -100.00\n"
        )),
        ["1 Refund of the insurance: A -33.33 B -33.33 C -33.34"]
    );
}

#[test]
fn a_refused_bill_changes_nothing() {
    let mut book = read("flat | A | 50 | 0\nflat | B | 70 | 0\n").unwrap();
    let nobody = Bill::new("Water", Key::Persons, Money::from_cents(500));
    let nothing = Bill::new("Water", Key::Area, Money::ZERO);
    assert_eq!(book.post(&nobody).unwrap_err(), BookError::NoWeights);
    assert_eq!(book.post(&nothing).unwrap_err(), BookError::EmptyBill);
    assert_eq!(
        Book::default().post(&nobody).unwrap_err(),
        BookError::NoWeights
    );
    assert!(book.postings().is_empty());
    assert_eq!(book.total("A"), Money::ZERO);
}
