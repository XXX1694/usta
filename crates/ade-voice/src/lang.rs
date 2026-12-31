use crate::pack::Pack;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Lang {
    #[default]
    English,
    Russian,
    Kazakh,
}

impl Lang {
    pub const ALL: [Lang; 3] = [Lang::English, Lang::Russian, Lang::Kazakh];

    pub fn code(self) -> &'static str {
        match self {
            Lang::English => "en",
            Lang::Russian => "ru",
            Lang::Kazakh => "kk",
        }
    }

    pub fn of_code(code: &str) -> Option<Self> {
        let short = code.split(['-', '_']).next().unwrap_or(code);
        let mut all = Self::ALL.into_iter();
        all.find(|lang| lang.code().eq_ignore_ascii_case(short))
    }

    pub fn pack(self) -> Pack {
        match self {
            Lang::English | Lang::Russian => Pack::EnRuUk,
            Lang::Kazakh => Pack::KkKy,
        }
    }
}
