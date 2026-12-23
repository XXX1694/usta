use crate::date::Date;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Period {
    first: Date,
    last: Date,
}

impl Period {
    fn starting(first: Date) -> Period {
        Period {
            first,
            last: first.next_month().previous_day(),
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

    fn following(self) -> Period {
        Period::starting(self.last.next_day())
    }
}

pub fn periods_until(opened: Date, until: Date) -> Vec<Period> {
    std::iter::successors(Some(Period::starting(opened)), |period| {
        Some(period.following())
    })
    .take_while(|period| period.last <= until)
    .collect()
}
