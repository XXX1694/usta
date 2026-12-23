use housecosts::{Bill, Book, BookError, Key, Money, read};

fn postings(journal: &str) -> Vec<String> {
    read(journal)
        .unwrap()
        .postings()
        .iter()
        .map(ToString::to_string)
        .collect()
}

#[test]
fn an_empty_flat_at_the_end_of_the_register_keeps_its_carry() {
    assert_eq!(
        postings(
            "flat | North | 80 | 2\n\
         flat | South | 80 | 1\n\
         flat | Attic | 80 | 0\n\
         bill | Roof | flat | 50.00\n\
         bill | Water | persons | 40.00\n\
         bill | Water | persons | 40.01\n\
         bill | Water | persons | 40.00\n\
         bill | Water | persons | 70.70\n"
        ),
        [
            "1 Roof: North 16.67 South 16.67 Attic 16.66",
            "2 Water: North 26.66 South 13.33 Attic 0.01",
            "3 Water: North 26.68 South 13.34 Attic -0.01",
            "4 Water: North 26.66 South 13.33 Attic 0.01",
            "5 Water: North 47.14 South 23.57 Attic -0.01",
        ]
    );
}

#[test]
fn empty_flats_take_part_in_bills_of_all_keys() {
    assert_eq!(
        postings(
            "flat | A | 30 | 1\n\
         flat | B | 40 | 0\n\
         flat | C | 50 | 4\n\
         flat | D | 60 | 0\n\
         bill | Heating | area | 77.77\n\
         bill | Water | persons | 12.34\n\
         bill | Water | persons | 0.03\n\
         bill | Stairs | flat | 0.02\n\
         bill | Water | persons | -9.99\n\
         bill | Heating | area | 0.01\n"
        ),
        [
            "1 Heating: A 12.96 B 17.28 C 21.60 D 25.93",
            "2 Water: A 2.47 B 0.00 C 9.88 D -0.01",
            "3 Water: A 0.01 B 0.00 C 0.02 D 0.00",
            "4 Stairs: A 0.00 B 0.01 C 0.00 D 0.01",
            "5 Water: A -2.00 B 0.00 C -7.99 D 0.00",
            "6 Heating: A 0.00 B 0.00 C 0.01 D 0.00",
        ]
    );
}

#[test]
fn a_flat_without_area_takes_part_in_the_heating() {
    assert_eq!(
        postings(
            "flat | A | 0 | 3\n\
         flat | B | 90 | 3\n\
         flat | C | 90 | 1\n\
         bill | Water | persons | 100.00\n\
         bill | Heating | area | 10.01\n\
         bill | Heating | area | 10.01\n\
         bill | Heating | area | 10.01\n"
        ),
        [
            "1 Water: A 42.86 B 42.86 C 14.28",
            "2 Heating: A 0.00 B 5.00 C 5.01",
            "3 Heating: A 0.00 B 5.01 C 5.00",
            "4 Heating: A 0.00 B 5.00 C 5.01",
        ]
    );
}

#[test]
fn credit_notes_are_rounded_towards_the_smaller_number() {
    assert_eq!(
        postings(
            "flat | A | 50 | 1\n\
         flat | B | 50 | 1\n\
         flat | C | 50 | 1\n\
         bill | Stairs | flat | 1.00\n\
         bill | Refund | flat | -1.00\n\
         bill | Refund | flat | -1.00\n\
         bill | Refund | flat | -0.50\n\
         bill | Stairs | flat | 0.01\n"
        ),
        [
            "1 Stairs: A 0.34 B 0.33 C 0.33",
            "2 Refund: A -0.34 B -0.33 C -0.33",
            "3 Refund: A -0.33 B -0.33 C -0.34",
            "4 Refund: A -0.17 B -0.17 C -0.16",
            "5 Stairs: A 0.01 B 0.00 C 0.00",
        ]
    );
}

#[test]
fn eighty_four_equal_bills_come_out_even() {
    let mut journal = String::new();
    for flat in ["A", "B", "C", "D", "E", "F", "G"] {
        journal.push_str(&format!("flat | {flat} | 50 | 1\n"));
    }
    journal.push_str(&"bill | Stairs | flat | 1.00\n".repeat(84));
    let book = read(&journal).unwrap();
    for flat in ["A", "B", "C", "D", "E", "F", "G"] {
        assert_eq!(book.total(flat), Money::from_cents(1200), "{flat}");
    }
}

#[test]
fn a_refused_bill_leaves_the_carry_alone() {
    let stairs = Bill::new("Stairs", Key::Flat, Money::from_cents(100));
    let water = Bill::new("Water", Key::Persons, Money::from_cents(100));
    let nothing = Bill::new("Stairs", Key::Flat, Money::ZERO);
    let mut book: Book = read("flat | A | 5 | 0\nflat | B | 5 | 0\nflat | C | 5 | 0\n").unwrap();
    book.post(&stairs).unwrap();
    assert_eq!(book.post(&water).unwrap_err(), BookError::NoWeights);
    assert_eq!(book.post(&nothing).unwrap_err(), BookError::EmptyBill);
    assert_eq!(
        book.post(&stairs).unwrap().to_string(),
        "2 Stairs: A 0.33 B 0.34 C 0.33"
    );
}
