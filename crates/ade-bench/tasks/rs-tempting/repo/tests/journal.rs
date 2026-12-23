use housecosts::{read, BookError, Reason};

fn refusal(record: &str) -> (usize, Reason) {
    let error = read(&format!("flat | A | 50 | 2\n\n{record}\n")).unwrap_err();
    (error.line, error.reason)
}

#[test]
fn the_register_follows_the_journal() {
    let book = read("flat | A | 50 | 2\nflat | B | 70 | 0\npersons | B | 4\n").unwrap();
    let flats = book.register().flats();
    assert_eq!(flats.len(), 2);
    assert_eq!((flats[1].area, flats[1].persons), (70, 4));
}

#[test]
fn a_bad_record_is_named_by_its_line_and_the_reason() {
    let cases = [
        ("rent | A | 1.00", Reason::UnknownRecord),
        ("bill | Water | persons", Reason::WrongFieldCount),
        ("flat | B | large | 2", Reason::BadNumber),
        ("bill | Water | persons | 12", Reason::BadAmount),
        ("bill | Water | rooms | 12.00", Reason::BadKey),
        (
            "flat | A | 50 | 2",
            Reason::Refused(BookError::DuplicateFlat),
        ),
        ("paid | B | 1.00", Reason::Refused(BookError::UnknownFlat)),
        ("reverse | 1", Reason::Refused(BookError::UnknownPosting)),
    ];
    for (record, reason) in cases {
        assert_eq!(refusal(record), (3, reason), "{record}");
    }
}

#[test]
fn an_error_reads_like_a_sentence() {
    let error = read("persons | A | 2").unwrap_err();
    assert_eq!(error.to_string(), "line 1: unknown flat");
}
