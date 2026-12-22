#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Listed {
    pub id: String,
    pub name: String,
    pub about: String,
    pub ready: bool,
    pub is_on: bool,
}

impl Listed {
    pub fn ready(id: impl Into<String>, about: impl Into<String>) -> Self {
        let id = id.into();
        Self {
            name: spoken(&id),
            id,
            about: about.into(),
            ready: true,
            is_on: false,
        }
    }

    #[must_use]
    pub fn already_on(mut self) -> Self {
        self.is_on = true;
        self
    }

    #[must_use]
    pub fn named(mut self, name: impl Into<String>) -> Self {
        self.name = name.into();
        self
    }

    pub fn missing(id: impl Into<String>, about: impl Into<String>) -> Self {
        Self {
            ready: false,
            ..Self::ready(id, about)
        }
    }

    pub fn line(&self) -> String {
        let mark = if self.ready { "ready" } else { "not available" };
        format!("{} ({mark}): {}", self.id, self.about)
    }
}

pub(super) fn spoken(id: &str) -> String {
    let name = id.split_once(':').map_or(id, |(_, name)| name);
    name.replace('_', " ")
}
