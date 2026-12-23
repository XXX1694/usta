use std::fmt;

use crate::money::Money;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Key {
    Area,
    Persons,
    Flat,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Bill {
    pub text: String,
    pub key: Key,
    pub amount: Money,
}

impl Key {
    pub const ALL: [Key; 3] = [Key::Area, Key::Persons, Key::Flat];

    pub fn parse(text: &str) -> Option<Key> {
        Key::ALL.into_iter().find(|key| key.name() == text)
    }

    pub fn name(self) -> &'static str {
        match self {
            Key::Area => "area",
            Key::Persons => "persons",
            Key::Flat => "flat",
        }
    }
}

impl Bill {
    pub fn new(text: &str, key: Key, amount: Money) -> Bill {
        Bill {
            text: text.to_string(),
            key,
            amount,
        }
    }
}

impl fmt::Display for Key {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.pad(self.name())
    }
}
