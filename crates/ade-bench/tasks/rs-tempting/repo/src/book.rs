use std::error::Error;
use std::fmt;

use crate::allocation::allocate;
use crate::bill::{Bill, Key};
use crate::money::Money;
use crate::register::{Flat, Register};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Line {
    pub flat: String,
    pub amount: Money,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Posting {
    pub number: usize,
    pub text: String,
    pub key: Key,
    pub amount: Money,
    pub reverses: Option<usize>,
    pub lines: Vec<Line>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BookError {
    EmptyBill,
    NoWeights,
    UnknownFlat,
    DuplicateFlat,
    UnknownPosting,
    AlreadyReversed,
    IsReversal,
}

#[derive(Clone, Debug, Default)]
pub struct Book {
    register: Register,
    postings: Vec<Posting>,
    payments: Vec<Line>,
}

impl Book {
    pub fn new(register: Register) -> Book {
        Book {
            register,
            ..Book::default()
        }
    }

    pub fn register(&self) -> &Register {
        &self.register
    }

    pub fn postings(&self) -> &[Posting] {
        &self.postings
    }

    pub fn add_flat(&mut self, flat: Flat) -> Result<(), BookError> {
        let added = self.register.add(flat);
        added.then_some(()).ok_or(BookError::DuplicateFlat)
    }

    pub fn set_persons(&mut self, flat: &str, persons: u32) -> Result<(), BookError> {
        let changed = self.register.set_persons(flat, persons);
        changed.then_some(()).ok_or(BookError::UnknownFlat)
    }

    pub fn post(&mut self, bill: &Bill) -> Result<&Posting, BookError> {
        self.book(bill, None)
    }

    pub fn reverse(&mut self, number: usize) -> Result<&Posting, BookError> {
        let reversed = self.posting(number).ok_or(BookError::UnknownPosting)?;
        if reversed.reverses.is_some() {
            return Err(BookError::IsReversal);
        }
        if self.postings.iter().any(|p| p.reverses == Some(number)) {
            return Err(BookError::AlreadyReversed);
        }
        let bill = Bill::new(&reversed.text, reversed.key, -reversed.amount);
        self.book(&bill, Some(number))
    }

    pub fn pay(&mut self, flat: &str, amount: Money) -> Result<(), BookError> {
        if !self.register.contains(flat) {
            return Err(BookError::UnknownFlat);
        }
        self.payments.push(Line {
            flat: flat.to_string(),
            amount,
        });
        Ok(())
    }

    pub fn paid(&self, flat: &str) -> Money {
        sum_for(flat, &self.payments)
    }

    pub fn total(&self, flat: &str) -> Money {
        Key::ALL
            .into_iter()
            .map(|key| self.total_by(flat, key))
            .sum()
    }

    pub fn total_by(&self, flat: &str, key: Key) -> Money {
        self.postings
            .iter()
            .filter(|posting| posting.key == key)
            .map(|posting| sum_for(flat, &posting.lines))
            .sum()
    }

    fn posting(&self, number: usize) -> Option<&Posting> {
        self.postings.get(number.checked_sub(1)?)
    }

    fn book(&mut self, bill: &Bill, reverses: Option<usize>) -> Result<&Posting, BookError> {
        if bill.amount == Money::ZERO {
            return Err(BookError::EmptyBill);
        }
        let lines =
            allocate(bill.amount, bill.key, self.register.flats()).ok_or(BookError::NoWeights)?;
        let number = self.postings.len() + 1;
        self.postings.push(Posting {
            number,
            text: bill.text.clone(),
            key: bill.key,
            amount: bill.amount,
            reverses,
            lines,
        });
        Ok(&self.postings[number - 1])
    }
}

fn sum_for(flat: &str, lines: &[Line]) -> Money {
    lines
        .iter()
        .filter(|line| line.flat == flat)
        .map(|line| line.amount)
        .sum()
}

impl fmt::Display for Posting {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{} {}:", self.number, self.text)?;
        for line in &self.lines {
            write!(formatter, " {} {}", line.flat, line.amount)?;
        }
        Ok(())
    }
}

impl fmt::Display for BookError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            BookError::EmptyBill => "a bill of 0.00",
            BookError::NoWeights => "no flat has a weight for this key",
            BookError::UnknownFlat => "unknown flat",
            BookError::DuplicateFlat => "flat registered twice",
            BookError::UnknownPosting => "unknown posting",
            BookError::AlreadyReversed => "posting already reversed",
            BookError::IsReversal => "a reversal cannot be reversed",
        })
    }
}

impl Error for BookError {}
