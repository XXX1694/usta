use crate::{Tongue, tongue};

const ENGLISH: [&str; 11] = [
    "zero", "one", "two", "three", "four", "five", "six", "seven", "eight", "nine", "ten",
];
const RUSSIAN: [&str; 11] = [
    "ноль",
    "одна",
    "две",
    "три",
    "четыре",
    "пять",
    "шесть",
    "семь",
    "восемь",
    "девять",
    "десять",
];
const KAZAKH: [&str; 11] = [
    "нөл",
    "бір",
    "екі",
    "үш",
    "төрт",
    "бес",
    "алты",
    "жеті",
    "сегіз",
    "тоғыз",
    "он",
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Plural {
    One,
    Few,
    Many,
    Other,
}

pub fn english(count: usize) -> Plural {
    match count {
        1 => Plural::One,
        _ => Plural::Other,
    }
}

pub fn russian(count: usize) -> Plural {
    match (count % 10, count % 100) {
        (_, 11..=14) => Plural::Many,
        (1, _) => Plural::One,
        (2..=4, _) => Plural::Few,
        _ => Plural::Many,
    }
}

pub fn kazakh(count: usize) -> Plural {
    english(count)
}

pub fn spelled(count: usize) -> String {
    let words = match tongue() {
        Tongue::English => ENGLISH.get(count),
        Tongue::Russian => RUSSIAN.get(count),
        Tongue::Kazakh => KAZAKH.get(count),
    };
    words.map_or_else(|| count.to_string(), |word| (*word).to_owned())
}
