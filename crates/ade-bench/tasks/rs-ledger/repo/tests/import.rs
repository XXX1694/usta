use ledger::{read, Reason};

fn refusal(record: &str) -> (usize, Reason) {
    let text = format!("# header\n\naccount | A | 2024-01-10 | Holder\n{record}\n");
    let error = read(&text).unwrap_err();
    (error.line, error.reason)
}

#[test]
fn accounts_come_with_their_entries_and_orders() {
    let accounts = read(
        "account | A | 2024-01-10 | Jon Aas\n\
         account | B | 2024-02-01 | Eva Holm\n\
         entry | A | 2024-01-10 | 1,000.00 | Deposit\n\
         order | B | 2024-02-29..2024-05-31 | monthly | -5.00 | Magazine\n",
    )
    .unwrap();
    assert_eq!(accounts.len(), 2);
    assert_eq!(accounts[0].holder(), "Jon Aas");
    assert_eq!(accounts[0].entries()[0].amount.to_string(), "1,000.00");
    assert_eq!(
        accounts[1].orders()[0].end.unwrap().to_string(),
        "2024-05-31"
    );
}

#[test]
fn a_bad_record_is_named_by_its_line_and_the_reason() {
    let cases = [
        ("transfer | A | 2024-01-10 | 1.00", Reason::UnknownRecord),
        ("entry | A | 2024-01-10 | 1.00", Reason::WrongFieldCount),
        ("entry | A | 2024-01-10 | | Text", Reason::EmptyField),
        ("entry | A | 2024-02-30 | 1.00 | Text", Reason::BadDate),
        ("entry | A | 2024-01-10 | 1 | Text", Reason::BadAmount),
        ("tariff | A | 1.00 | 0.00 | -2.00", Reason::BadRate),
        (
            "order | A | 2024-01-10 | weekly | 1.00 | Text",
            Reason::BadRhythm,
        ),
        (
            "entry | B | 2024-01-10 | 1.00 | Text",
            Reason::UnknownAccount,
        ),
        (
            "account | A | 2024-01-10 | Holder",
            Reason::DuplicateAccount,
        ),
        (
            "entry | A | 2024-01-09 | 1.00 | Text",
            Reason::BeforeOpening,
        ),
    ];
    for (record, reason) in cases {
        assert_eq!(refusal(record), (4, reason), "{record}");
    }
}

#[test]
fn an_error_reads_like_a_sentence() {
    let error = read("entry | A | 2024-01-10 | 1.00 | Text").unwrap_err();
    assert_eq!(error.to_string(), "line 1: account not opened yet");
}
