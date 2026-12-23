use crate::account::Entry;
use crate::date::Date;
use crate::money::Money;
use crate::period::Period;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Rhythm {
    Monthly,
    Quarterly,
    Yearly,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StandingOrder {
    pub first: Date,
    pub end: Option<Date>,
    pub rhythm: Rhythm,
    pub amount: Money,
    pub text: String,
}

impl Rhythm {
    pub fn parse(text: &str) -> Option<Rhythm> {
        match text {
            "monthly" => Some(Rhythm::Monthly),
            "quarterly" => Some(Rhythm::Quarterly),
            "yearly" => Some(Rhythm::Yearly),
            _ => None,
        }
    }

    fn months(self) -> usize {
        match self {
            Rhythm::Monthly => 1,
            Rhythm::Quarterly => 3,
            Rhythm::Yearly => 12,
        }
    }

    fn after(self, date: Date) -> Date {
        (0..self.months()).fold(date, |day, _| day.next_month())
    }
}

impl StandingOrder {
    pub fn due_between(&self, from: Date, to: Date) -> Vec<Date> {
        let end = self.end.map_or(to, |end| end.min(to));
        std::iter::successors(Some(self.first), |day| Some(self.rhythm.after(*day)))
            .take_while(|day| *day <= end)
            .filter(|day| *day >= from)
            .collect()
    }

    pub fn entries_in(&self, period: Period) -> Vec<Entry> {
        self.due_between(period.first(), period.last())
            .into_iter()
            .map(|date| Entry {
                date,
                amount: self.amount,
                text: self.text.clone(),
            })
            .collect()
    }
}
