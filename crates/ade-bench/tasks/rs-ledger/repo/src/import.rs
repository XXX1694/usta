use std::error::Error;
use std::fmt;

use crate::account::{Account, Entry};
use crate::date::Date;
use crate::fees::Tariff;
use crate::money::{Money, Rate};
use crate::orders::{Rhythm, StandingOrder};

const SEPARATOR: char = '|';
const RANGE: &str = "..";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reason {
    UnknownRecord,
    WrongFieldCount,
    EmptyField,
    BadDate,
    BadAmount,
    BadRate,
    BadRhythm,
    UnknownAccount,
    DuplicateAccount,
    BeforeOpening,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ImportError {
    pub line: usize,
    pub reason: Reason,
}

pub fn read(text: &str) -> Result<Vec<Account>, ImportError> {
    let mut accounts = Vec::new();
    for (index, line) in text.lines().enumerate() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        read_record(line, &mut accounts).map_err(|reason| ImportError {
            line: index + 1,
            reason,
        })?;
    }
    Ok(accounts)
}

fn read_record(line: &str, accounts: &mut Vec<Account>) -> Result<(), Reason> {
    let fields: Vec<&str> = line.split(SEPARATOR).map(str::trim).collect();
    if fields.iter().any(|field| field.is_empty()) {
        return Err(Reason::EmptyField);
    }
    match fields[0] {
        "account" => read_account(&fields[1..], accounts),
        "tariff" => read_tariff(&fields[1..], accounts),
        "entry" => read_entry(&fields[1..], accounts),
        "order" => read_order(&fields[1..], accounts),
        _ => Err(Reason::UnknownRecord),
    }
}

fn read_account(fields: &[&str], accounts: &mut Vec<Account>) -> Result<(), Reason> {
    let [id, opened, holder] = exactly(fields)?;
    if accounts.iter().any(|account| account.id() == id) {
        return Err(Reason::DuplicateAccount);
    }
    accounts.push(Account::new(id, holder, date(opened)?));
    Ok(())
}

fn read_tariff(fields: &[&str], accounts: &mut [Account]) -> Result<(), Reason> {
    let [id, fee, free_from, rate] = exactly(fields)?;
    let account = find(accounts, id)?;
    account.set_tariff(Tariff {
        monthly_fee: amount(fee)?,
        free_from: amount(free_from)?,
        overdraft_rate: Rate::parse(rate).ok_or(Reason::BadRate)?,
    });
    Ok(())
}

fn read_entry(fields: &[&str], accounts: &mut [Account]) -> Result<(), Reason> {
    let [id, day, value, text] = exactly(fields)?;
    let account = find(accounts, id)?;
    let accepted = account.add_entry(Entry {
        date: date(day)?,
        amount: amount(value)?,
        text: text.to_string(),
    });
    accepted.then_some(()).ok_or(Reason::BeforeOpening)
}

fn read_order(fields: &[&str], accounts: &mut [Account]) -> Result<(), Reason> {
    let [id, days, rhythm, value, text] = exactly(fields)?;
    let account = find(accounts, id)?;
    let (first, end) = date_range(days)?;
    let accepted = account.add_order(StandingOrder {
        first,
        end,
        rhythm: Rhythm::parse(rhythm).ok_or(Reason::BadRhythm)?,
        amount: amount(value)?,
        text: text.to_string(),
    });
    accepted.then_some(()).ok_or(Reason::BeforeOpening)
}

fn exactly<'a, const COUNT: usize>(fields: &[&'a str]) -> Result<[&'a str; COUNT], Reason> {
    fields.try_into().map_err(|_| Reason::WrongFieldCount)
}

fn find<'a>(accounts: &'a mut [Account], id: &str) -> Result<&'a mut Account, Reason> {
    accounts
        .iter_mut()
        .find(|account| account.id() == id)
        .ok_or(Reason::UnknownAccount)
}

fn date(text: &str) -> Result<Date, Reason> {
    Date::parse(text).ok_or(Reason::BadDate)
}

fn date_range(text: &str) -> Result<(Date, Option<Date>), Reason> {
    match text.split_once(RANGE) {
        Some((first, end)) => Ok((date(first)?, Some(date(end)?))),
        None => Ok((date(text)?, None)),
    }
}

fn amount(text: &str) -> Result<Money, Reason> {
    Money::parse(text).ok_or(Reason::BadAmount)
}

impl fmt::Display for Reason {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Reason::UnknownRecord => "unknown record",
            Reason::WrongFieldCount => "wrong number of fields",
            Reason::EmptyField => "empty field",
            Reason::BadDate => "not a date",
            Reason::BadAmount => "not an amount",
            Reason::BadRate => "not a rate",
            Reason::BadRhythm => "not a rhythm",
            Reason::UnknownAccount => "account not opened yet",
            Reason::DuplicateAccount => "account opened twice",
            Reason::BeforeOpening => "date before the opening of the account",
        })
    }
}

impl fmt::Display for ImportError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "line {}: {}", self.line, self.reason)
    }
}

impl Error for ImportError {}
