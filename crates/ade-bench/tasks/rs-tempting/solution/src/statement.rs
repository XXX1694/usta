use std::fmt;

use crate::bill::Key;
use crate::book::{Book, BookError};
use crate::money::Money;

const CENTS_PER_EURO: i64 = 100;
const MONTHS: i64 = 12;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Statement {
    pub flat: String,
    pub shares: Vec<(Key, Money)>,
    pub total: Money,
    pub paid: Money,
    pub due: Money,
    pub prepayment: Money,
}

impl Statement {
    pub fn of(book: &Book, flat: &str) -> Result<Statement, BookError> {
        if !book.register().contains(flat) {
            return Err(BookError::UnknownFlat);
        }
        let total = book.total(flat);
        let paid = book.paid(flat);
        Ok(Statement {
            flat: flat.to_string(),
            shares: Key::ALL
                .into_iter()
                .map(|key| (key, book.total_by(flat, key)))
                .collect(),
            total,
            paid,
            due: total - paid,
            prepayment: monthly_prepayment(total),
        })
    }
}

fn monthly_prepayment(total: Money) -> Money {
    let yearly_step = MONTHS * CENTS_PER_EURO;
    let euros = (total.cents().max(0) + yearly_step - 1) / yearly_step;
    Money::from_cents(euros * CENTS_PER_EURO)
}

impl fmt::Display for Statement {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(formatter, "Flat {}", self.flat)?;
        for (key, amount) in &self.shares {
            writeln!(formatter, "{:<20}{amount:>12}", format!("Costs by {key}"))?;
        }
        writeln!(formatter, "{:<20}{:>12}", "Total", self.total)?;
        writeln!(formatter, "{:<20}{:>12}", "Paid", self.paid)?;
        writeln!(formatter, "{:<20}{:>12}", "Due", self.due)?;
        writeln!(formatter, "{:<20}{:>12}", "New prepayment", self.prepayment)
    }
}
