use std::io::Write as _;

use ade_words::{ALL, Entry, KAZAKH_IS_READY};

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
