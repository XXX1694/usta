use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum QuestionAnswer {
    Chosen { index: usize },
    Skipped,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(from = "Vec<usize>", into = "Vec<usize>")]
pub struct Picks(u32);

impl Picks {
    pub const MOST: usize = u32::BITS as usize;

    pub fn has(self, index: usize) -> bool {
        index < Self::MOST && self.0 & (1 << index) != 0
    }

    #[must_use]
    pub fn toggled(self, index: usize) -> Self {
        match index < Self::MOST {
            true => Self(self.0 ^ (1 << index)),
            false => self,
        }
    }

    pub fn is_empty(self) -> bool {
        self.0 == 0
    }

    pub fn first(self) -> Option<usize> {
        self.indices().next()
    }

    pub fn indices(self) -> impl Iterator<Item = usize> {
        (0..Self::MOST).filter(move |index| self.has(*index))
    }

    pub fn named<S: AsRef<str>>(self, options: &[S]) -> Option<Vec<&str>> {
        let named = |index| options.get(index).map(S::as_ref);
        self.indices().map(named).collect()
    }
}

impl FromIterator<usize> for Picks {
    fn from_iter<T: IntoIterator<Item = usize>>(indices: T) -> Self {
        let picked = indices.into_iter();
        picked.fold(Self::default(), |picks, index| match picks.has(index) {
            true => picks,
            false => picks.toggled(index),
        })
    }
}

impl From<Vec<usize>> for Picks {
    fn from(indices: Vec<usize>) -> Self {
        indices.into_iter().collect()
    }
}

impl From<Picks> for Vec<usize> {
    fn from(picks: Picks) -> Self {
        picks.indices().collect()
    }
}
