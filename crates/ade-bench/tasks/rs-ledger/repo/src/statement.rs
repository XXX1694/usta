use std::fmt;

use crate::account::{Account, Entry};
use crate::date::Date;
use crate::money::Money;
use crate::period::{periods_until, Period};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Line {
    pub date: Date,
    pub text: String,
    pub amount: Money,
    pub balance: Money,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Statement {
    pub account: String,
    pub holder: String,
    pub number: usize,
    pub period: Period,
    pub opening: Money,
    pub lines: Vec<Line>,
    pub closing: Money,
}

pub fn statements(account: &Account, until: Date) -> Vec<Statement> {
    let mut opening = Money::ZERO;
    periods_until(account.opened(), until)
        .into_iter()
        .enumerate()
        .map(|(index, period)| {
            let statement = Statement::build(account, index + 1, period, opening);
            opening = statement.closing;
            statement
        })
        .collect()
}

impl Statement {
    fn build(account: &Account, number: usize, period: Period, opening: Money) -> Statement {
        let mut movements = account.movements_in(period);
        let charges = account.tariff().charges(period, opening, &movements);
        movements.extend(charges);
        let lines = running_lines(opening, movements);
        Statement {
            account: account.id().to_string(),
            holder: account.holder().to_string(),
            number,
            period,
            opening,
            closing: lines.last().map_or(opening, |line| line.balance),
            lines,
        }
    }

    pub fn credits(&self) -> Money {
        self.amounts().filter(|amount| !amount.is_negative()).sum()
    }

    pub fn debits(&self) -> Money {
        self.amounts().filter(|amount| amount.is_negative()).sum()
    }

    fn amounts(&self) -> impl Iterator<Item = Money> + '_ {
        self.lines.iter().map(|line| line.amount)
    }
}

fn running_lines(opening: Money, movements: Vec<Entry>) -> Vec<Line> {
    let mut balance = opening;
    movements
        .into_iter()
        .map(|movement| {
            balance += movement.amount;
            Line {
                date: movement.date,
                text: movement.text,
                amount: movement.amount,
                balance,
            }
        })
        .collect()
}

impl fmt::Display for Statement {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(
            formatter,
            "{} {}, statement {}",
            self.account, self.holder, self.number
        )?;
        writeln!(
            formatter,
            "{} to {}",
            self.period.first(),
            self.period.last()
        )?;
        writeln!(formatter, "{:<36}{:>14}", "Opening balance", self.opening)?;
        for line in &self.lines {
            writeln!(
                formatter,
                "{}  {:<24}{:>14}",
                line.date, line.text, line.amount
            )?;
        }
        writeln!(formatter, "{:<36}{:>14}", "Closing balance", self.closing)
    }
}
