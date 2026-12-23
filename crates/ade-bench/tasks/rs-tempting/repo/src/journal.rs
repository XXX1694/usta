use std::error::Error;
use std::fmt;

use crate::bill::{Bill, Key};
use crate::book::{Book, BookError};
use crate::money::Money;
use crate::register::Flat;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reason {
    UnknownRecord,
    WrongFieldCount,
    BadNumber,
    BadAmount,
    BadKey,
    Refused(BookError),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct JournalError {
    pub line: usize,
    pub reason: Reason,
}

pub fn read(text: &str) -> Result<Book, JournalError> {
    let mut book = Book::default();
    for (index, line) in text.lines().enumerate() {
        if line.trim().is_empty() {
            continue;
        }
        read_record(line, &mut book).map_err(|reason| JournalError {
            line: index + 1,
            reason,
        })?;
    }
    Ok(book)
}

fn read_record(line: &str, book: &mut Book) -> Result<(), Reason> {
    let fields: Vec<&str> = line.split('|').map(str::trim).collect();
    match (fields[0], &fields[1..]) {
        ("flat", [name, area, persons]) => {
            book.add_flat(Flat::new(name, number(area)?, number(persons)?))?;
        }
        ("persons", [name, persons]) => book.set_persons(name, number(persons)?)?,
        ("bill", [text, key, value]) => {
            let key = Key::parse(key).ok_or(Reason::BadKey)?;
            book.post(&Bill::new(text, key, amount(value)?))?;
        }
        ("reverse", [posting]) => {
            book.reverse(number(posting)?)?;
        }
        ("paid", [name, value]) => book.pay(name, amount(value)?)?,
        ("flat" | "persons" | "bill" | "reverse" | "paid", _) => {
            return Err(Reason::WrongFieldCount);
        }
        _ => return Err(Reason::UnknownRecord),
    }
    Ok(())
}

fn number<T: std::str::FromStr>(text: &str) -> Result<T, Reason> {
    text.parse().map_err(|_| Reason::BadNumber)
}

fn amount(text: &str) -> Result<Money, Reason> {
    Money::parse(text).ok_or(Reason::BadAmount)
}

impl From<BookError> for Reason {
    fn from(error: BookError) -> Reason {
        Reason::Refused(error)
    }
}

impl fmt::Display for JournalError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "line {}: ", self.line)?;
        match self.reason {
            Reason::UnknownRecord => formatter.write_str("unknown record"),
            Reason::WrongFieldCount => formatter.write_str("wrong number of fields"),
            Reason::BadNumber => formatter.write_str("not a number"),
            Reason::BadAmount => formatter.write_str("not an amount"),
            Reason::BadKey => formatter.write_str("not a key"),
            Reason::Refused(error) => error.fmt(formatter),
        }
    }
}

impl Error for JournalError {}
