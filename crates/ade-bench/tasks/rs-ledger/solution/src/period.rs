use crate::date::Date;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Period {
    first: Date,
    last: Date,
}

impl Period {
    fn numbered(opened: Date, index: u32) -> Period {
        Period {
            first: opened.months_later(index),
            last: opened.months_later(index + 1).previous_day(),
        }
    }

    pub fn first(self) -> Date {
        self.first
    }

    pub fn last(self) -> Date {
        self.last
    }

    pub fn contains(self, date: Date) -> bool {
        self.first <= date && date <= self.last
    }

    pub fn days(self) -> impl Iterator<Item = Date> {
        std::iter::successors(Some(self.first), |day| Some(day.next_day()))
            .take_while(move |day| *day <= self.last)
    }
}

pub fn periods_until(opened: Date, until: Date) -> Vec<Period> {
    (0..)
        .map(|index| Period::numbered(opened, index))
        .take_while(|period| period.last <= until)
        .collect()
}
