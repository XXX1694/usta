use ade_words::{Tongue, again, said_in};

pub(crate) fn heard(english: &str) -> String {
    said_in(Tongue::Russian, || again(english).into_owned())
}

pub(crate) fn left_in_english(english: &str, names: &[&str]) -> Vec<String> {
    let told = heard(english);
    let outside_quotes = told.split(['«', '»']).step_by(2);
    let words = outside_quotes.flat_map(|told| told.split(|it: char| !it.is_ascii_alphabetic()));
    words
        .filter(|word| word.len() > 1 && !names.contains(word))
        .map(str::to_owned)
        .collect()
}
