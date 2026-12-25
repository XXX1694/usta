pub mod figures;
pub mod plural;
mod recalled;
mod tongue;

pub use self::plural::Plural;
pub use self::tongue::{Here, Tongue, here, said_in, speak, tongue};

#[derive(Clone, Copy, Debug)]
pub struct Entry {
    pub name: &'static str,
    pub said: [&'static [&'static str]; 3],
    pub room: Option<(u16, &'static str)>,
}

pub fn capital(text: &impl ToString) -> String {
    let text = text.to_string();
    let mut letters = text.chars();
    match letters.next() {
        Some(first) => first.to_uppercase().chain(letters).collect(),
        None => text,
    }
}

pub fn small(text: &str) -> String {
    let word = text.split_whitespace().next().unwrap_or_default();
    let is_a_plain_word =
        word.chars().all(char::is_alphabetic) && word.chars().skip(1).all(char::is_lowercase);
    let mut letters = text.chars();
    match letters.next().filter(|_| is_a_plain_word) {
        Some(first) => first.to_lowercase().chain(letters).collect(),
        None => text.to_owned(),
    }
}

include!(concat!(env!("OUT_DIR"), "/words.rs"));
