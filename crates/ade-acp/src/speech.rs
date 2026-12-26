use serde_json::{Map, Value, json};

const VERSION: &str = "2.0";
pub(crate) const NOT_KNOWN: i64 = -32_601;
pub(crate) const BAD_WORDS: i64 = -32_602;
pub(crate) const INTERNAL: i64 = -32_603;
pub(crate) const WANTS_A_SIGN_IN: i64 = -32_000;
pub(crate) const NOT_FOUND: i64 = -32_002;
pub(crate) const CANCELLED: i64 = -32_800;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Refusal {
    pub(crate) code: i64,
    pub(crate) said: String,
}

impl Refusal {
    pub(crate) fn new(code: i64, said: impl Into<String>) -> Self {
        Self {
            code,
            said: said.into(),
        }
    }

    fn read(error: &Value) -> Self {
        let text = |value: Option<&Value>| value.and_then(Value::as_str).map(str::to_owned);
        let mut said = text(error.get("message")).unwrap_or_default();
        let data = error.get("data");
        let details = data.and_then(|data| data.get("details").or_else(|| data.get("message")));
        let more = text(details).or_else(|| text(data));
        if let Some(more) = more.filter(|more| !said.contains(more.as_str())) {
            said = [said, more].join("\n").trim().to_owned();
        }
        let code = error.get("code").and_then(Value::as_i64);
        Self::new(code.unwrap_or_default(), said)
    }
}

pub(crate) type Answer = Result<Value, Refusal>;

#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Heard {
    Asks {
        id: Value,
        method: String,
        about: Value,
    },
    Tells {
        method: String,
        about: Value,
    },
    Answers {
        number: u64,
        answer: Answer,
    },
}

pub(crate) fn heard(line: &[u8]) -> Option<Heard> {
    let mut said: Map<String, Value> = serde_json::from_slice(line).ok()?;
    let id = said.remove("id").filter(|id| !id.is_null());
    let about = said.remove("params").unwrap_or_default();
    match (said.remove("method"), id) {
        (Some(Value::String(method)), Some(id)) => Some(Heard::Asks { id, method, about }),
        (Some(Value::String(method)), None) => Some(Heard::Tells { method, about }),
        (None, Some(id)) => Some(Heard::Answers {
            number: id.as_u64()?,
            answer: match said.remove("error").filter(|error| !error.is_null()) {
                Some(error) => Err(Refusal::read(&error)),
                None => Ok(said.remove("result").unwrap_or_default()),
            },
        }),
        _ => None,
    }
}

pub(crate) fn asking(number: u64, method: &str, about: &Value) -> String {
    json!({ "jsonrpc": VERSION, "id": number, "method": method, "params": about }).to_string()
}

pub(crate) fn telling(method: &str, about: &Value) -> String {
    json!({ "jsonrpc": VERSION, "method": method, "params": about }).to_string()
}

pub(crate) fn answering(id: &Value, answer: Answer) -> String {
    match answer {
        Ok(result) => json!({ "jsonrpc": VERSION, "id": id, "result": result }),
        Err(refusal) => {
            let error = json!({ "code": refusal.code, "message": refusal.said });
            json!({ "jsonrpc": VERSION, "id": id, "error": error })
        }
    }
    .to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn read(line: &str) -> Option<Heard> {
        heard(line.as_bytes())
    }

    #[test]
    fn each_kind_of_word_is_known_and_the_rest_is_noise() {
        let asks = read(r#"{"jsonrpc":"2.0","id":"a-1","method":"fs/read_text_file","params":{}}"#);
        assert!(matches!(asks, Some(Heard::Asks { id, .. }) if id == "a-1"));
        let tells = read(r#"{"method":"session/update","params":{"sessionId":"x"}}"#);
        assert!(matches!(tells, Some(Heard::Tells { about, .. }) if about["sessionId"] == "x"));
        let answers = read(r#"{"id":4,"result":{"stopReason":"end_turn"}}"#);
        assert!(matches!(
            answers,
            Some(Heard::Answers {
                number: 4,
                answer: Ok(_)
            })
        ));
        for noise in [
            "Loaded cached credentials.",
            "",
            "7",
            "[]",
            r#"{"id":"x","result":1}"#,
            r#"{"hello":1}"#,
        ] {
            assert_eq!(read(noise), None, "{noise}");
        }
    }

    #[test]
    fn a_refusal_says_everything_it_was_told_once() {
        let told = |error: &str| match read(&format!(r#"{{"id":1,"error":{error}}}"#)) {
            Some(Heard::Answers {
                answer: Err(refusal),
                ..
            }) => refusal,
            other => panic!("{other:?}"),
        };
        let bare = told(r#"{"code":-32000,"message":"Authentication required"}"#);
        assert_eq!(
            bare,
            Refusal::new(WANTS_A_SIGN_IN, "Authentication required")
        );
        let more = told(r#"{"code":-32603,"message":"Internal error","data":{"details":"quota"}}"#);
        assert_eq!(more.said, "Internal error\nquota");
        let same = told(r#"{"code":1,"message":"No such file: a","data":"No such file"}"#);
        assert_eq!(same.said, "No such file: a");
        let written = answering(&json!("a"), Err(Refusal::new(NOT_KNOWN, "no")));
        assert_eq!(
            written,
            r#"{"jsonrpc":"2.0","id":"a","error":{"code":-32601,"message":"no"}}"#
        );
    }
}
