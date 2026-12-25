use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Guest {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub always_asks: bool,
}

impl Guest {
    pub fn named(id: impl Into<String>, name: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            name: name.into(),
            always_asks: false,
        }
    }

    #[must_use]
    pub fn always_asking(mut self, always_asks: bool) -> Self {
        self.always_asks = always_asks;
        self
    }
}
