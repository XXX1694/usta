use housecosts::{read, Book, BookError, Money};

fn house(records: &str) -> Book {
    read(&format!(
        "flat | A | 50 | 2\nflat | B | 50 | 3\nflat | C | 50 | 1\n{records}"
    ))
    .unwrap()
}

fn last(book: &Book) -> String {
    book.postings().last().unwrap().to_string()
}

#[test]
fn a_reversal_has_the_opposite_amounts() {
    let book = house("bill | Roof | area | 200.00\nbill | Water | persons | 90.00\nreverse | 1\n");
    assert_eq!(last(&book), "3 Roof: A -66.67 B -66.67 C -66.66");
    let reversal = &book.postings()[2];
    assert_eq!(reversal.reverses, Some(1));
    assert_eq!(reversal.amount, Money::from_cents(-20_000));
}

#[test]
fn a_bill_after_a_reversal_is_shared_as_if_nothing_had_happened() {
    let book = house("bill | Roof | area | 100.00\nreverse | 1\nbill | Door | area | 50.00\n");
    assert_eq!(last(&book), "3 Door: A 16.67 B 16.67 C 16.66");
}

#[test]
fn a_posting_is_reversed_only_once() {
    let mut book = house("bill | Roof | area | 90.00\nreverse | 1\n");
    assert_eq!(book.reverse(1).unwrap_err(), BookError::AlreadyReversed);
    assert_eq!(book.reverse(2).unwrap_err(), BookError::IsReversal);
    assert_eq!(book.reverse(3).unwrap_err(), BookError::UnknownPosting);
    assert_eq!(book.reverse(0).unwrap_err(), BookError::UnknownPosting);
    assert_eq!(book.postings().len(), 2);
}
