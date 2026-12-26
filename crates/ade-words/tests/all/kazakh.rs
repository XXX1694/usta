use std::io::Write as _;

use ade_words::{ALL, Entry, KAZAKH_IS_READY, Tongue, figures, here};

const KAZAKH: usize = 2;
const ONLY_TYPED: &str = "_also";
const AN_AUXILIARY: usize = 5;
const A_NOUN: usize = 7;
const A_LETTER: usize = 7;
const ONE_PART_IN: usize = 10;

fn letters(text: &str) -> usize {
    text.chars().count()
}

fn longest(entry: &Entry, tongue: usize) -> usize {
    let forms = entry.said[tongue].iter();
    forms.map(|form| letters(form)).max().unwrap_or_default()
}

fn beside_a_name(entry: &Entry) -> usize {
    match entry.said[0].iter().any(|form| form.contains('{')) {
        true => A_NOUN,
        false => 0,
    }
}

fn room(entry: &Entry) -> usize {
    let longest = longest(entry, 0).max(longest(entry, 1));
    match entry.room {
        Some((px, _)) => usize::from(px) / A_LETTER,
        None => longest + longest / ONE_PART_IN + AN_AUXILIARY + beside_a_name(entry),
    }
}

#[test]
fn what_is_not_said_in_kazakh_is_counted() {
    let silent = ALL.iter().filter(|entry| entry.said[KAZAKH].is_empty());
    let silent: Vec<&str> = silent.map(|entry| entry.name).collect();
    writeln!(
        std::io::stderr(),
        "Kazakh: {} of {} are not said yet",
        silent.len(),
        ALL.len()
    )
    .unwrap();
    assert!(!KAZAKH_IS_READY || silent.is_empty(), "{silent:#?}");
}

#[test]
fn a_kazakh_word_is_no_longer_than_its_place() {
    let shown = ALL.iter().filter(|entry| !entry.name.ends_with(ONLY_TYPED));
    let long = shown.filter(|entry| longest(entry, KAZAKH) > room(entry));
    let long: Vec<String> = long
        .map(|entry| {
            let (room, forms) = (room(entry), entry.said[KAZAKH]);
            format!("{}: {room}: {forms:?}", entry.name)
        })
        .collect();
    assert!(long.is_empty(), "{long:#?}");
}

#[test]
fn times_and_sizes_in_kazakh() {
    let _here = here(Tongue::Kazakh);
    let told = [
        figures::age(7 * 60),
        figures::age(49 * 3600),
        figures::length(3_780),
        figures::left(0),
        figures::left(130 * 60),
        figures::left(4 * 86_400 + 600),
        figures::disk(1_536),
        figures::day(11, 24),
        figures::on_weekday("15:45", 0),
        figures::grouped(55_000),
    ];
    assert_eq!(
        told.map(|text| text.replace('\u{a0}', "~")),
        [
            "7~мин",
            "2~күн",
            "1~сағ 3~мин",
            "бір минут",
            "2~сағ 10~мин",
            "4~күн",
            "1,5~КБ",
            "24~жел",
            "дүйсенбіде 15:45",
            "55~000",
        ]
    );
}

#[test]
fn a_verb_with_a_colon_begins_small_inside_a_sentence() {
    assert_eq!(ade_words::small("Оқуда: split.rs"), "оқуда: split.rs");
    assert_eq!(ade_words::small("README: read"), "README: read");
}
