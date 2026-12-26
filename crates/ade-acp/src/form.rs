use serde_json::{Value, json};

use crate::said::{seen, seen_line, word};

const FORM: &str = "form";

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Form {
    pub(crate) question: String,
    pub(crate) labels: Vec<String>,
    field: String,
    values: Vec<String>,
}

pub(crate) fn declined() -> Value {
    json!({ "action": "decline" })
}

fn choices(field: &Value) -> Option<(Vec<String>, Vec<String>)> {
    if word(field, "type") != Some("string") {
        return None;
    }
    if let Some(titled) = field.get("oneOf").and_then(Value::as_array) {
        let pairs = titled.iter().map(|option| {
            let value = word(option, "const")?;
            let title = seen_line(word(option, "title").unwrap_or(value));
            Some((title, value.to_owned()))
        });
        return Some(pairs.collect::<Option<Vec<_>>>()?.into_iter().unzip());
    }
    let values = field.get("enum")?.as_array()?.iter();
    let values: Option<Vec<String>> = values.map(|it| Some(it.as_str()?.to_owned())).collect();
    let values = values?;
    Some((
        values.iter().map(|value| seen_line(value)).collect(),
        values,
    ))
}

impl Form {
    pub(crate) fn read(asked: &Value) -> Option<Self> {
        let fields = asked.get("requestedSchema")?.get("properties")?;
        let fields = fields
            .as_object()
            .filter(|_| word(asked, "mode") == Some(FORM))?;
        let (name, field) = fields.iter().next().filter(|_| fields.len() == 1)?;
        let (labels, values) = choices(field)?;
        let mut different = labels.clone();
        different.sort();
        different.dedup();
        let is_clear = !labels.is_empty() && different.len() == labels.len();
        is_clear.then(|| Self {
            question: seen(word(asked, "message").unwrap_or(name)),
            labels,
            field: name.clone(),
            values,
        })
    }

    pub(crate) fn filled(&self, picked: Option<usize>) -> Value {
        match picked.and_then(|picked| self.values.get(picked)) {
            Some(value) => json!({
                "action": "accept",
                "content": { &self.field: value },
            }),
            None => declined(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn asked(properties: Value) -> Value {
        json!({
            "mode": "form", "message": "Which size?", "sessionId": "x",
            "requestedSchema": { "type": "object", "properties": properties },
        })
    }

    #[test]
    fn one_field_with_a_choice_is_a_card_and_its_answer_goes_back_as_it_was_named() {
        let named = json!({ "size": { "type": "string", "oneOf": [
            { "const": "s", "title": "Small" }, { "const": "l", "title": "Large" },
        ] } });
        let form = Form::read(&asked(named)).unwrap();
        assert_eq!(form.question, "Which size?");
        assert_eq!(form.labels, ["Small", "Large"]);
        let filled = form.filled(Some(1));
        assert_eq!(
            filled,
            json!({ "action": "accept", "content": { "size": "l" } })
        );
        assert_eq!(form.filled(None), declined());
        let bare = json!({ "size": { "type": "string", "enum": ["s", "l"] } });
        assert_eq!(Form::read(&asked(bare)).unwrap().labels, ["s", "l"]);
    }

    #[test]
    fn what_usta_cannot_show_is_no_card() {
        for odd in [
            json!({ "name": { "type": "string" } }),
            json!({ "a": { "type": "string", "enum": ["x"] }, "b": { "type": "boolean" } }),
            json!({ "a": { "type": "string", "enum": [] } }),
            json!({ "a": { "type": "string", "enum": ["same", "same"] } }),
            json!({ "a": { "type": "array", "items": {} } }),
        ] {
            assert_eq!(Form::read(&asked(odd.clone())), None, "{odd}");
        }
        let page = json!({ "mode": "url", "message": "Open it", "url": "https://a.example" });
        assert_eq!(Form::read(&page), None);
    }
}
