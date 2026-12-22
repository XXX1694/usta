use serde_json::{Map, Value};

use crate::table;

pub(super) struct Fields<'a> {
    map: &'a Map<String, Value>,
}

impl<'a> Fields<'a> {
    pub(super) fn of(value: &'a Value) -> Result<Self, String> {
        match value {
            Value::Object(map) => Ok(Self { map }),
            _ => Err("The arguments must be an object.".to_owned()),
        }
    }

    pub(super) fn within(value: &'a Value) -> Option<Self> {
        value.as_object().map(|map| Self { map })
    }

    pub(super) fn get(&self, names: &[&str]) -> Option<&'a Value> {
        names
            .iter()
            .find_map(|name| self.map.get(*name))
            .filter(|value| !value.is_null())
    }

    pub(super) fn text(&self, names: &[&str]) -> Option<&'a str> {
        self.get(names).and_then(Value::as_str)
    }

    pub(super) fn word(&self, names: &[&str]) -> String {
        match self.get(names) {
            Some(Value::String(text)) => one_line(text),
            Some(Value::Number(number)) => number.to_string(),
            Some(Value::Bool(on)) => on.to_string(),
            _ => String::new(),
        }
    }

    pub(super) fn line(&self, names: &[&str], most: usize) -> Result<String, String> {
        let text = self.word(names);
        if text.chars().count() > most {
            return Err(format!("{} is over {most} characters.", names[0]));
        }
        Ok(text)
    }

    pub(super) fn is_on(&self, names: &[&str]) -> bool {
        match self.get(names) {
            Some(Value::Bool(on)) => *on,
            Some(Value::String(text)) => text == "true",
            _ => false,
        }
    }

    pub(super) fn list(&self, names: &[&str]) -> Result<Vec<Value>, String> {
        match self.get(names) {
            None => Ok(Vec::new()),
            Some(Value::Array(list)) => Ok(list.clone()),
            Some(Value::String(text)) => match serde_json::from_str(text) {
                Ok(Value::Array(list)) => Ok(list),
                _ => Err(format!("{} must be a list.", names[0])),
            },
            Some(_) => Err(format!("{} must be a list.", names[0])),
        }
    }
}

pub(super) fn one_line(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

pub(super) fn slug(text: &str) -> String {
    let mut slug = String::new();
    for letter in text.trim().chars().flat_map(char::to_lowercase) {
        if letter.is_alphanumeric() {
            slug.push(letter);
        } else if !slug.is_empty() && !slug.ends_with('-') {
            slug.push('-');
        }
    }
    slug.trim_end_matches('-').to_owned()
}

pub(super) fn number(value: &Value) -> Option<f64> {
    match value {
        Value::Number(number) => number.as_f64().filter(|value| value.is_finite()),
        Value::String(text) => table::number(text, false),
        _ => None,
    }
}

pub(super) fn words(value: &Value) -> String {
    match value {
        Value::String(text) => one_line(text),
        Value::Null => String::new(),
        other => other.to_string(),
    }
}
