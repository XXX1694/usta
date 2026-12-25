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

pub fn turned(english: &str) -> &str {
    let here = match tongue() {
        Tongue::English => return english,
        Tongue::Russian => 1,
        Tongue::Kazakh => 2,
    };
    let mut known = ALL.iter().filter(|entry| entry.said[0] == [english]);
    let own = known.find_map(|entry| entry.said[here].first().copied());
    own.unwrap_or(english)
}

pub fn capital(text: &impl ToString) -> String {
    let text = text.to_string();
    let mut letters = text.chars();
    match letters.next() {
        Some(first) => first.to_uppercase().chain(letters).collect(),
        None => text,
    }
}

include!(concat!(env!("OUT_DIR"), "/words.rs"));
