use ade_words::plural::{self, Plural};
use ade_words::{Tongue, figures, here, said_in, speak, tongue};

#[test]
fn a_range_with_equal_ends_is_one_number() {
    assert_eq!(figures::between(4, 8), "4–8");
    assert_eq!(figures::between(15, 15), "15");
}

#[test]
fn plurals_of_russian() {
    for (count, form) in [
        (0, Plural::Many),
        (1, Plural::One),
        (2, Plural::Few),
        (4, Plural::Few),
        (5, Plural::Many),
        (11, Plural::Many),
        (12, Plural::Many),
        (14, Plural::Many),
        (21, Plural::One),
        (22, Plural::Few),
        (25, Plural::Many),
        (101, Plural::One),
        (111, Plural::Many),
    ] {
        assert_eq!(plural::russian(count), form, "{count}");
    }
}

#[test]
fn in_kazakh_only_one_is_one() {
    assert_eq!(plural::kazakh(1), Plural::One);
    for count in [0, 2, 5, 11, 21, 101] {
        assert_eq!(plural::kazakh(count), Plural::Other, "{count}");
    }
    let _here = here(Tongue::Kazakh);
    assert_eq!(plural::spelled(3), "үш");
    assert_eq!(plural::spelled(12), "12");
}

#[test]
fn a_long_number_is_told_in_groups_of_three() {
    for (count, english, russian) in [
        (7, "7", "7"),
        (6_900, "6,900", "6\u{a0}900"),
        (55_000, "55,000", "55\u{a0}000"),
        (1_234_567, "1,234,567", "1\u{a0}234\u{a0}567"),
    ] {
        assert_eq!(figures::grouped(count), english);
        assert_eq!(
            said_in(Tongue::Russian, || figures::grouped(count)),
            russian
        );
    }
}

#[test]
fn a_tongue_is_spoken_on_its_thread_and_then_the_old_one_again() {
    assert_eq!(tongue(), Tongue::English);
    {
        let _here = here(Tongue::Russian);
        assert_eq!(tongue(), Tongue::Russian);
        assert_eq!(said_in(Tongue::English, tongue), Tongue::English);
        assert_eq!(tongue(), Tongue::Russian);
        let beside = std::thread::spawn(tongue).join().unwrap();
        assert_eq!(beside, Tongue::English);
    }
    assert_eq!(tongue(), Tongue::English);
    speak(Tongue::English);
    assert_eq!(Tongue::of_code("ru-KZ"), Some(Tongue::Russian));
    assert_eq!(Tongue::of_code("de"), None);
}

#[test]
fn numbers_in_english_and_in_russian() {
    let told = || {
        [
            figures::age(59),
            figures::age(7 * 60),
            figures::age(49 * 3600),
            figures::clock(41),
            figures::clock(156),
            figures::length(156),
            figures::length(3_780),
            figures::left(0),
            figures::left(130 * 60),
            figures::left(24 * 3600),
            figures::left(30 * 3600),
            figures::left(4 * 86_400 + 600),
            figures::disk(512),
            figures::disk(1_536),
            figures::disk(1_288_490_189),
            figures::tokens(940),
            figures::tokens(1_250),
            figures::tokens(200_000),
            figures::tokens(1_500_000),
            figures::day(11, 24),
            figures::on_weekday("15:45", 0),
        ]
    };
    assert_eq!(
        told(),
        [
            "now",
            "7m",
            "2d",
            "41s",
            "2m 36s",
            "2m 36s",
            "1h 3m",
            "a minute",
            "2 h 10 min",
            "1 day",
            "1 day 6 h",
            "4 days",
            "512 B",
            "1.5 KB",
            "1.2 GB",
            "940",
            "1.2k",
            "200k",
            "1.5M",
            "Dec 24",
            "15:45 on Monday",
        ]
    );
    let _here = here(Tongue::Russian);
    assert_eq!(
        told().map(|text| text.replace('\u{a0}', "~")),
        [
            "сейчас",
            "7~мин",
            "2~д",
            "41~с",
            "2~мин 36~с",
            "2~мин 36~с",
            "1~ч 3~мин",
            "минуту",
            "2~ч 10~мин",
            "1~день",
            "1~день 6~ч",
            "4~дня",
            "512~Б",
            "1,5~КБ",
            "1,2~ГБ",
            "940",
            "1,2k",
            "200k",
            "1,5M",
            "24~дек",
            "15:45 в понедельник",
        ]
    );
}

#[test]
fn money_has_the_decimal_point_of_the_tongue() {
    let told = || figures::money(40.82);
    assert_eq!(told(), "40.82");
    assert_eq!(said_in(Tongue::Russian, told), "40,82");
    assert_eq!(said_in(Tongue::Kazakh, told), "40,82");
    assert_eq!(said_in(Tongue::Russian, || figures::money(10.1)), "10,10");
}
