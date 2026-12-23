use crate::account::Entry;
use crate::money::{Money, Rate};
use crate::period::Period;

const FEE_TEXT: &str = "Account fee";
const INTEREST_TEXT: &str = "Overdraft interest";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Tariff {
    pub monthly_fee: Money,
    pub free_from: Money,
    pub overdraft_rate: Rate,
}

impl Tariff {
    pub fn charges(&self, period: Period, opening: Money, movements: &[Entry]) -> Vec<Entry> {
        let balances = daily_balances(period, opening, movements);
        [
            (FEE_TEXT, self.fee(&balances)),
            (INTEREST_TEXT, self.interest(&balances)),
        ]
        .into_iter()
        .filter(|(_, amount)| *amount != Money::ZERO)
        .map(|(text, amount)| Entry {
            date: period.last(),
            amount,
            text: text.to_string(),
        })
        .collect()
    }

    fn fee(&self, balances: &[Money]) -> Money {
        let waived = balances.iter().all(|balance| *balance >= self.free_from);
        if waived {
            Money::ZERO
        } else {
            -self.monthly_fee
        }
    }

    fn interest(&self, balances: &[Money]) -> Money {
        self.overdraft_rate.interest(
            balances
                .iter()
                .copied()
                .filter(|balance| balance.is_negative()),
        )
    }
}

fn daily_balances(period: Period, opening: Money, movements: &[Entry]) -> Vec<Money> {
    let mut balance = opening;
    let mut pending = movements.iter().peekable();
    period
        .days()
        .map(|day| {
            while let Some(movement) = pending.next_if(|movement| movement.date == day) {
                balance += movement.amount;
            }
            balance
        })
        .collect()
}
