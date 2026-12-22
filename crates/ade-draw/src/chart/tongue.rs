const ENGLISH: [&str; 12] = [
    "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
];
const RUSSIAN: [&str; 12] = [
    "янв", "фев", "мар", "апр", "мая", "июн", "июл", "авг", "сен", "окт", "ноя", "дек",
];

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Tongue {
    #[default]
    English,
    Russian,
}

impl Tongue {
    pub fn of(texts: &[&str]) -> Self {
        let is_cyrillic = |letter: char| matches!(letter, 'а'..='я' | 'А'..='Я' | 'ё' | 'Ё');
        if texts.iter().any(|text| text.chars().any(is_cyrillic)) {
            Self::Russian
        } else {
            Self::English
        }
    }

    pub(super) fn month(self, ix: usize) -> Option<&'static str> {
        match self {
            Self::English => ENGLISH.get(ix),
            Self::Russian => RUSSIAN.get(ix),
        }
        .copied()
    }

    pub(super) fn day(self, day: u8, month: &str) -> String {
        match self {
            Self::English => format!("{month} {day}"),
            Self::Russian => format!("{day} {month}"),
        }
    }
}
