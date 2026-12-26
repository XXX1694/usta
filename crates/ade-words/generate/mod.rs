mod check;
mod facts;
mod kazakh;
mod read;
mod write;

use std::collections::BTreeMap;

const CHOICES: &str = "choices";
pub const TONGUES: [&str; 3] = ["en", "ru", "kk"];
pub const KAZAKH: usize = 2;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Kind {
    Text,
    Count,
    Spelled,
    Choice(String),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Param {
    pub name: String,
    pub kind: Kind,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Piece {
    Text(String),
    Param { name: String, is_capital: bool },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Said {
    Plain(Vec<Piece>),
    Forms(BTreeMap<String, Vec<Piece>>),
}

#[derive(Clone, Debug)]
pub struct Word {
    pub area: String,
    pub key: String,
    pub line: usize,
    pub kazakh_line: usize,
    pub with: Vec<Param>,
    pub said: [Option<Said>; 3],
    pub room: Option<Room>,
    pub was: Vec<Vec<Piece>>,
}

#[derive(Clone, Debug)]
pub struct Room {
    pub px: u16,
    pub face: String,
}

pub type Choices = BTreeMap<String, Vec<String>>;

impl Word {
    pub fn place(&self) -> String {
        format!("words/{}.toml:{}: {}", self.area, self.line, self.key)
    }

    pub fn place_in(&self, at: usize) -> String {
        match at {
            KAZAKH => kazakh::place(&self.area, self.kazakh_line, &self.key),
            _ => self.place(),
        }
    }

    pub fn selector(&self) -> Option<&Param> {
        self.with.iter().find(|param| param.kind != Kind::Text)
    }
}

pub fn generated(
    files: &[(String, String)],
    kazakh: &[(String, String)],
) -> Result<String, Vec<String>> {
    let mut mistakes = Vec::new();
    let mut choices = Choices::new();
    let mut words = Vec::new();
    for (area, text) in files {
        let read = match area == CHOICES {
            true => read::choices(text).map(|read| choices.extend(read)),
            false => read::words(area, text).map(|read| words.extend(read)),
        };
        if let Err(found) = read {
            mistakes.extend(found);
        }
    }
    mistakes.extend(kazakh::joined(&mut words, kazakh));
    mistakes.extend(
        words
            .iter()
            .flat_map(|word| check::mistakes(word, &choices)),
    );
    match mistakes.is_empty() {
        true => Ok(write::rust(&words, &choices)),
        false => Err(mistakes),
    }
}
