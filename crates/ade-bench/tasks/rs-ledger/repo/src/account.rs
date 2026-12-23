use crate::date::Date;
use crate::fees::Tariff;
use crate::money::Money;
use crate::orders::StandingOrder;
use crate::period::Period;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Entry {
    pub date: Date,
    pub amount: Money,
    pub text: String,
}

#[derive(Clone, Debug)]
pub struct Account {
    id: String,
    holder: String,
    opened: Date,
    tariff: Tariff,
    entries: Vec<Entry>,
    orders: Vec<StandingOrder>,
}

impl Account {
    pub fn new(id: &str, holder: &str, opened: Date) -> Account {
        Account {
            id: id.to_string(),
            holder: holder.to_string(),
            opened,
            tariff: Tariff::default(),
            entries: Vec::new(),
            orders: Vec::new(),
        }
    }

    pub fn id(&self) -> &str {
        &self.id
    }

    pub fn holder(&self) -> &str {
        &self.holder
    }

    pub fn opened(&self) -> Date {
        self.opened
    }

    pub fn tariff(&self) -> &Tariff {
        &self.tariff
    }

    pub fn entries(&self) -> &[Entry] {
        &self.entries
    }

    pub fn orders(&self) -> &[StandingOrder] {
        &self.orders
    }

    pub fn set_tariff(&mut self, tariff: Tariff) {
        self.tariff = tariff;
    }

    pub fn add_entry(&mut self, entry: Entry) -> bool {
        let accepted = entry.date >= self.opened;
        if accepted {
            self.entries.push(entry);
        }
        accepted
    }

    pub fn add_order(&mut self, order: StandingOrder) -> bool {
        let accepted = order.first >= self.opened;
        if accepted {
            self.orders.push(order);
        }
        accepted
    }

    pub fn movements_in(&self, period: Period) -> Vec<Entry> {
        let mut movements: Vec<Entry> = self
            .entries
            .iter()
            .filter(|entry| period.contains(entry.date))
            .cloned()
            .collect();
        for order in &self.orders {
            movements.extend(order.entries_in(period));
        }
        movements.sort_by_key(|entry| entry.date);
        movements
    }
}
