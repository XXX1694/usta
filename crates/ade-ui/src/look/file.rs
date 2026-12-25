use std::cell::RefCell;
use std::collections::HashSet;

use gpui_kit::{Hsla, Rgba};
use toml::de::{DeTable, DeValue};

use super::kit::written;

const MOST_CONTRAST: f32 = 21.0;
const HEX: usize = "#rrggbb".len();
const HEX_CLEAR: usize = "#rrggbbaa".len();

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Wrong {
    Unreadable(String),
    Missing(String),
    Unclear(String),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Mistake {
    pub line: Option<usize>,
    pub wrong: Wrong,
}

pub struct Source<'a> {
    text: &'a str,
    table: DeTable<'a>,
    asked: RefCell<HashSet<(&'static str, &'static str)>>,
}

pub trait Written: Sized {
    fn read(value: &DeValue<'_>) -> Option<Self>;

    fn write(&self) -> String;

    #[cfg(test)]
    fn colours(&self) -> Vec<Hsla>;
}

impl Written for Hsla {
    fn read(value: &DeValue<'_>) -> Option<Self> {
        let text = value.as_str()?;
        let is_whole = matches!(text.len(), HEX | HEX_CLEAR);
        let color = is_whole.then(|| Rgba::try_from(text).ok())??;
        Some(color.into())
    }

    fn write(&self) -> String {
        format!("\"{}\"", written(*self))
    }

    #[cfg(test)]
    fn colours(&self) -> Vec<Hsla> {
        vec![*self]
    }
}

impl<const N: usize> Written for [Hsla; N] {
    fn read(value: &DeValue<'_>) -> Option<Self> {
        let colours = value.as_array()?.iter();
        let colours: Option<Vec<Hsla>> = colours.map(|one| Hsla::read(one.get_ref())).collect();
        colours?.try_into().ok()
    }

    fn write(&self) -> String {
        let colours: Vec<String> = self.iter().map(Written::write).collect();
        format!("[{}]", colours.join(", "))
    }

    #[cfg(test)]
    fn colours(&self) -> Vec<Hsla> {
        self.to_vec()
    }
}

impl Written for f32 {
    fn read(value: &DeValue<'_>) -> Option<Self> {
        let written = match value {
            DeValue::Float(share) => share.as_str(),
            DeValue::Integer(whole) => whole.as_str(),
            _ => return None,
        };
        let share: f32 = written.parse().ok()?;
        (0.0..=MOST_CONTRAST).contains(&share).then_some(share)
    }

    fn write(&self) -> String {
        self.to_string()
    }

    #[cfg(test)]
    fn colours(&self) -> Vec<Hsla> {
        Vec::new()
    }
}

impl Written for String {
    fn read(value: &DeValue<'_>) -> Option<Self> {
        value.as_str().map(str::to_owned)
    }

    fn write(&self) -> String {
        format!("{self:?}")
    }

    #[cfg(test)]
    fn colours(&self) -> Vec<Hsla> {
        Vec::new()
    }
}

impl<'a> Source<'a> {
    pub fn parse(text: &'a str) -> Result<Self, Mistake> {
        let table = DeTable::parse(text).map_err(|error| Mistake {
            line: error.span().map(|span| line_of(text, span.start)),
            wrong: Wrong::Unreadable(error.message().to_owned()),
        })?;
        Ok(Self {
            text,
            table: table.into_inner(),
            asked: RefCell::default(),
        })
    }

    pub fn head<T: Written>(&self, key: &'static str) -> Result<T, Mistake> {
        let found = self.head_if_there(key)?;
        found.ok_or_else(|| missing(key.to_owned()))
    }

    pub fn head_if_there<T: Written>(&self, key: &'static str) -> Result<Option<T>, Mistake> {
        self.asked.borrow_mut().insert(("", key));
        let found = self.table.get(key).map(|value| {
            let line = line_of(self.text, value.span().start);
            T::read(value.get_ref()).ok_or_else(|| self.unclear(line, value.span()))
        });
        found.transpose()
    }

    pub fn nobody_asked_for(&self) -> Vec<String> {
        let asked = self.asked.borrow();
        let is_asked = |group: &str, role: &str| asked.iter().any(|it| *it == (group, role));
        let mut left = Vec::new();
        for (key, value) in &self.table {
            let key: &str = key.get_ref();
            match value.get_ref().as_table() {
                Some(roles) => {
                    for role in roles.keys() {
                        let role: &str = role.get_ref();
                        if !is_asked(key, role) {
                            left.push(format!("{key}.{role}"));
                        }
                    }
                }
                None if !is_asked("", key) => left.push(key.to_owned()),
                None => {}
            }
        }
        left
    }

    pub fn maybe<T: Written>(
        &self,
        group: &'static str,
        role: &'static str,
    ) -> Result<Option<T>, Mistake> {
        self.asked.borrow_mut().insert((group, role));
        let group = self.table.get(group);
        let group = group.and_then(|group| group.get_ref().as_table());
        let Some(value) = group.and_then(|group| group.get(role)) else {
            return Ok(None);
        };
        let line = line_of(self.text, value.span().start);
        match T::read(value.get_ref()) {
            Some(read) => Ok(Some(read)),
            None => Err(self.unclear(line, value.span())),
        }
    }

    pub fn value<T: Written>(
        &self,
        group: &'static str,
        role: &'static str,
        base: Option<T>,
    ) -> Result<T, Mistake> {
        let found = self.maybe(group, role)?;
        found
            .or(base)
            .ok_or_else(|| missing(format!("{group}.{role}")))
    }

    fn unclear(&self, line: usize, span: std::ops::Range<usize>) -> Mistake {
        let written = self.text.get(span).unwrap_or_default();
        Mistake {
            line: Some(line),
            wrong: Wrong::Unclear(written.trim_matches('"').to_owned()),
        }
    }
}

fn missing(role: String) -> Mistake {
    Mistake {
        line: None,
        wrong: Wrong::Missing(role),
    }
}

fn line_of(text: &str, at: usize) -> usize {
    let before = text.get(..at).unwrap_or(text);
    before.matches('\n').count() + 1
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_wrong_value_is_named_with_its_line() {
        let text = "[ground]\npage = \"#050505\"\ninset = \"#12345\"\ncard = 7\n";
        let source = Source::parse(text).unwrap();
        assert!(source.value::<Hsla>("ground", "page", None).is_ok());
        let unclear = |line, said: &str| Mistake {
            line: Some(line),
            wrong: Wrong::Unclear(said.to_owned()),
        };
        assert_eq!(
            source.value::<Hsla>("ground", "inset", None),
            Err(unclear(3, "#12345"))
        );
        assert_eq!(
            source.value::<Hsla>("ground", "card", None),
            Err(unclear(4, "7"))
        );
        assert_eq!(
            source.value::<Hsla>("ground", "hover", None),
            Err(missing("ground.hover".to_owned()))
        );
        let broken = Source::parse("[ground]\npage = \n").err();
        assert_eq!(broken.and_then(|mistake| mistake.line), Some(2));
    }

    #[test]
    fn a_share_is_a_number_and_a_list_has_its_length() {
        let text = "[a]\nring = 0.55\nwhole = 1\nbelow = -1\nseries = [\"#111111\", \"#222222\"]\n";
        let source = Source::parse(text).unwrap();
        assert_eq!(source.value("a", "ring", None), Ok(0.55_f32));
        assert_eq!(source.value("a", "whole", None), Ok(1.0_f32));
        assert!(source.value::<f32>("a", "below", None).is_err());
        assert!(source.value::<[Hsla; 2]>("a", "series", None).is_ok());
        assert!(source.value::<[Hsla; 3]>("a", "series", None).is_err());
    }
}
