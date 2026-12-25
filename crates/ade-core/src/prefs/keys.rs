use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct OwnKeys(BTreeMap<String, Value>);

fn strokes(written: &Value) -> Option<Vec<&str>> {
    match written {
        Value::String(one) => Some(vec![one]),
        Value::Array(many) => many.iter().map(Value::as_str).collect(),
        _ => None,
    }
}

impl OwnKeys {
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    pub fn holds(&self, command: &str) -> bool {
        self.0.contains_key(command)
    }

    pub fn written(&self) -> impl Iterator<Item = (&str, Option<Vec<&str>>)> {
        let all = self.0.iter();
        all.map(|(command, written)| (command.as_str(), strokes(written)))
    }

    pub fn choose(&mut self, command: &str, strokes: Vec<String>) {
        let strokes = strokes.into_iter().map(Value::String).collect();
        self.0.insert(command.to_owned(), Value::Array(strokes));
    }

    pub fn forget(&mut self, command: &str) {
        self.0.remove(command);
    }
}
