use ledger::{Money, Rate};

fn shown(text: &str) -> Option<String> {
    Money::parse(text).map(|money| money.to_string())
}

#[test]
fn amounts_are_read_and_printed() {
    assert_eq!(shown("12.50").as_deref(), Some("12.50"));
    assert_eq!(shown("-0.05").as_deref(), Some("-0.05"));
    assert_eq!(shown("1234567.89").as_deref(), Some("1,234,567.89"));
    assert_eq!(shown("-1,234.56").as_deref(), Some("-1,234.56"));
}

#[test]
fn malformed_amounts_are_refused() {
    for text in [
        "",
        "-",
        "12",
        "12.5",
        "12.345",
        ".50",
        "12,34.56",
        "1234,567.00",
        "+1.00",
    ] {
        assert_eq!(shown(text), None, "{text:?}");
    }
}

#[test]
fn interest_is_rounded_to_the_nearest_cent() {
    let rate = Rate::parse("10.00").unwrap();
    let days = |cents: i64, count: usize| std::iter::repeat_n(Money::from_cents(cents), count);
    assert_eq!(rate.interest(days(-10_000, 30)), Money::from_cents(-82));
    assert_eq!(rate.interest(days(-20_000, 28)), Money::from_cents(-153));
    assert_eq!(rate.interest(days(0, 30)), Money::ZERO);
}

#[test]
fn a_rate_is_never_negative() {
    assert_eq!(Rate::parse("-1.00"), None);
}
