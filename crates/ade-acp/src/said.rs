use ade_core::asked::is_plain;
use ade_core::{Can, plain};
use serde::de::DeserializeOwned;
use serde::{Deserialize, Deserializer};
use serde_json::Value;

use crate::able::{told_of_commands, told_of_settings};

const JOINERS: [char; 2] = ['\u{200c}', '\u{200d}'];
const LONGEST_TITLE: usize = 200;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum Kind {
    Read,
    Edit,
    Delete,
    Move,
    Search,
    Execute,
    Think,
    Fetch,
    SwitchMode,
    #[serde(other)]
    Other,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum Status {
    Pending,
    InProgress,
    Completed,
    Failed,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub(crate) struct Location {
    pub(crate) path: String,
}

#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub(crate) struct Call {
    pub(crate) tool_call_id: String,
    #[serde(deserialize_with = "unless_odd")]
    pub(crate) title: Option<String>,
    #[serde(deserialize_with = "unless_odd")]
    pub(crate) name: Option<String>,
    #[serde(deserialize_with = "unless_odd")]
    pub(crate) kind: Option<Kind>,
    #[serde(deserialize_with = "unless_odd")]
    pub(crate) status: Option<Status>,
    #[serde(deserialize_with = "unless_odd")]
    pub(crate) content: Option<Vec<Value>>,
    #[serde(deserialize_with = "unless_odd")]
    pub(crate) locations: Option<Vec<Location>>,
    #[serde(deserialize_with = "unless_odd")]
    pub(crate) raw_input: Option<Value>,
    #[serde(deserialize_with = "unless_odd")]
    pub(crate) raw_output: Option<Value>,
    #[serde(rename = "_meta", deserialize_with = "unless_odd")]
    pub(crate) meta: Option<Value>,
    #[serde(skip)]
    pub(crate) beside: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Chunk {
    pub(crate) message: Option<String>,
    pub(crate) text: String,
}

#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
#[serde(default)]
pub(crate) struct Usage {
    pub(crate) used: u64,
    pub(crate) size: u64,
    #[serde(deserialize_with = "unless_odd")]
    pub(crate) cost: Option<Cost>,
}

#[derive(Clone, Debug, PartialEq, Deserialize)]
pub(crate) struct Cost {
    pub(crate) amount: f64,
    pub(crate) currency: String,
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Update {
    Says(Chunk),
    Thinks(Chunk),
    Calls(Box<Call>),
    Plans(Vec<Value>),
    Uses(Usage),
    IsCalled(String),
    Can(Box<Can>),
    StandsIn(String),
    Compacts { is_over: bool },
    Notes(String),
    Unknown(String),
}

pub(crate) fn unless_odd<'de, D: Deserializer<'de>, T: DeserializeOwned>(
    source: D,
) -> Result<Option<T>, D::Error> {
    let written = Value::deserialize(source)?;
    Ok(serde_json::from_value(written).ok())
}

pub(crate) fn word<'a>(of: &'a Value, key: &str) -> Option<&'a str> {
    of.get(key)
        .and_then(Value::as_str)
        .filter(|word| !word.is_empty())
}

pub(crate) fn first<'a>(input: &'a Value, keys: &[&str]) -> Option<&'a str> {
    keys.iter().find_map(|key| word(input, key))
}

pub(crate) fn seen(text: &str) -> String {
    let may_be_seen = |mark: &char| is_plain(*mark) || JOINERS.contains(mark);
    plain(text).chars().filter(may_be_seen).collect()
}

pub(crate) fn seen_line(text: &str) -> String {
    let text = seen(text);
    let words: Vec<&str> = text.split_whitespace().collect();
    words.join(" ").chars().take(LONGEST_TITLE).collect()
}

pub(crate) fn text_of(block: &Value) -> Option<String> {
    let text = match word(block, "type")? {
        "text" => word(block, "text")?.to_owned(),
        "resource" => word(block.get("resource")?, "text")?.to_owned(),
        "resource_link" => {
            let uri = word(block, "uri")?;
            format!("[{}]({uri})", word(block, "name").unwrap_or(uri))
        }
        _ => return None,
    };
    Some(seen(&text))
}

fn chunk(update: &Value) -> Option<Chunk> {
    Some(Chunk {
        message: word(update, "messageId").map(str::to_owned),
        text: text_of(update.get("content")?)?,
    })
}

fn note(update: &Value) -> Option<String> {
    let title = seen_line(word(update, "title")?);
    Some(match word(update, "description") {
        Some(more) => format!("**{title}**\n\n{}", seen(more)),
        None => format!("**{title}**"),
    })
}

fn known(kind: &str, update: &Value) -> Option<Update> {
    Some(match kind {
        "agent_message_chunk" => Update::Says(chunk(update)?),
        "agent_thought_chunk" => Update::Thinks(chunk(update)?),
        "tool_call" | "tool_call_update" => {
            let call = Call::deserialize(update).ok()?;
            (!call.tool_call_id.is_empty()).then(|| Update::Calls(Box::new(call)))?
        }
        "plan" => Update::Plans(update.get("entries")?.as_array()?.clone()),
        "usage_update" => Update::Uses(Usage::deserialize(update).ok()?),
        "session_info_update" => Update::IsCalled(seen_line(word(update, "title")?)),
        "available_commands_update" => Update::Can(Box::new(told_of_commands(update))),
        "config_option_update" => Update::Can(Box::new(told_of_settings(update))),
        "current_mode_update" => Update::StandsIn(word(update, "currentModeId")?.to_owned()),
        "compaction_update" => Update::Compacts {
            is_over: word(update, "status").is_some_and(|status| status != "in_progress"),
        },
        "notice" => Update::Notes(note(update)?),
        _ => return None,
    })
}

pub(crate) fn update(said: &Value) -> Update {
    let kind = word(said, "sessionUpdate").unwrap_or_default();
    known(kind, said).unwrap_or_else(|| Update::Unknown(kind.chars().take(40).collect()))
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn what_is_odd_in_a_call_does_not_spoil_the_rest() {
        let said = json!({
            "sessionUpdate": "tool_call",
            "toolCallId": "t1",
            "title": 7,
            "kind": "teleport",
            "status": "completed",
            "locations": "nowhere",
            "rawInput": { "command": "make" },
        });
        let Update::Calls(call) = update(&said) else {
            panic!("a call");
        };
        assert_eq!(
            (call.title, call.kind, call.locations),
            (None, Some(Kind::Other), None)
        );
        assert_eq!(call.status, Some(Status::Completed));
        assert_eq!(call.raw_input, Some(json!({ "command": "make" })));
    }

    #[test]
    fn what_is_not_known_is_named_and_nothing_else() {
        let odd = json!({ "sessionUpdate": "token_usage", "usage": { "totalTokens": 5 } });
        assert_eq!(update(&odd), Update::Unknown("token_usage".to_owned()));
        let bare = json!({ "sessionUpdate": "tool_call", "title": "no name" });
        assert_eq!(update(&bare), Update::Unknown("tool_call".to_owned()));
        assert_eq!(update(&json!(null)), Update::Unknown(String::new()));
    }

    #[test]
    fn signs_nobody_sees_do_not_come_into_the_chat() {
        assert_eq!(seen("\u{1b}[31mred\u{1b}[0m\u{202e}txt\u{7}"), "redtxt");
        assert_eq!(seen("👩\u{200d}💻\n\tok"), "👩\u{200d}💻\n\tok");
        assert_eq!(seen_line("Run\n  the\ttests"), "Run the tests");
    }

    #[test]
    fn a_picture_by_its_address_is_a_link_and_not_a_picture() {
        let link = json!({ "type": "resource_link", "name": "Log", "uri": "file:///a/log" });
        assert_eq!(text_of(&link).as_deref(), Some("[Log](file:///a/log)"));
        let image = json!({ "type": "image", "uri": "https://a.example/x.png", "data": "" });
        assert_eq!(text_of(&image), None);
    }
}
