use std::time::Duration;

use ade_core::Can;
use serde_json::{Value, json};
use tokio::sync::mpsc;
use tokio::time::{Instant, timeout_at};

use crate::able::{told_at_the_start, told_of_settings};
use crate::lacks::Lacks;
use crate::link::{Link, Word};
use crate::said::word;
use crate::speech::{Answer, Heard, NOT_KNOWN, Refusal};
use crate::talk::{Begins, Over};

pub(crate) const PROTOCOL: u64 = 1;
const GREETS_WITHIN: Duration = Duration::from_secs(20);
const OPENS_WITHIN: Duration = Duration::from_secs(60);
const DID_NOT_OPEN: &str = "It did not open a session within a minute";
const NOT_YET: &str = "Usta answers this once the session is open";

pub(crate) enum NoStart {
    Lacks(Lacks),
    IsGone,
}

impl NoStart {
    pub(crate) fn over(self, left: impl FnOnce() -> Lacks) -> Over {
        Over::Lacks(match self {
            NoStart::Lacks(lacks) => lacks,
            NoStart::IsGone => left(),
        })
    }
}

pub(crate) struct Opened {
    pub(crate) conversation: String,
    pub(crate) can: Can,
}

struct Opening<'a> {
    link: &'a mut Link,
    words: &'a mut mpsc::Receiver<Word>,
}

fn abilities() -> Value {
    json!({
        "fs": { "readTextFile": true, "writeTextFile": true },
        "terminal": true,
        "auth": { "terminal": true },
        "elicitation": { "form": {} },
        "session": { "notices": {}, "compaction": {} },
    })
}

impl Opening<'_> {
    async fn asks(
        &mut self,
        method: &str,
        about: &Value,
        (within, late): (Duration, &Lacks),
    ) -> Result<Answer, NoStart> {
        let asked = self.link.asks(method, about);
        let due = Instant::now() + within;
        loop {
            let heard = timeout_at(due, self.words.recv()).await;
            match heard.map_err(|_| NoStart::Lacks(late.clone()))? {
                None => return Err(NoStart::IsGone),
                Some(Word::Babbles) => return Err(NoStart::Lacks(Lacks::Acp)),
                Some(Word::Heard(Heard::Answers { number, answer })) if number == asked => {
                    return Ok(answer);
                }
                Some(Word::Heard(Heard::Asks { id, .. })) => {
                    self.link
                        .answers(&id, Err(Refusal::new(NOT_KNOWN, NOT_YET)));
                }
                Some(Word::Heard(_)) => {}
            }
        }
    }
}

pub(crate) async fn opens(
    begins: &Begins,
    link: &mut Link,
    words: &mut mpsc::Receiver<Word>,
) -> Result<Opened, NoStart> {
    let mut opening = Opening { link, words };
    let refused = |refusal: Refusal| NoStart::Lacks(Lacks::refused(&refusal));
    let greets = (GREETS_WITHIN, &Lacks::Update);
    let opens = (OPENS_WITHIN, &Lacks::Unknown(DID_NOT_OPEN.to_owned()));
    let hello = json!({
        "protocolVersion": PROTOCOL,
        "clientCapabilities": abilities(),
        "clientInfo": { "name": "usta", "title": "Usta", "version": env!("CARGO_PKG_VERSION") },
    });
    let met = opening.asks("initialize", &hello, greets).await?;
    let met = met.map_err(refused)?;
    match met.get("protocolVersion").and_then(Value::as_u64) {
        Some(PROTOCOL) => {}
        Some(other) => return Err(NoStart::Lacks(Lacks::Protocol(other))),
        None => return Err(NoStart::Lacks(Lacks::Acp)),
    }
    let mut can = told_at_the_start(&met);
    let place = json!({ "cwd": begins.folder, "mcpServers": begins.servers });
    let Some(known) = &begins.conversation else {
        let opened = opening.asks("session/new", &place, opens).await?;
        let opened = opened.map_err(refused)?;
        let id = word(&opened, "sessionId").map(str::to_owned);
        can.learns(told_of_settings(&opened));
        return Ok(Opened {
            conversation: id.ok_or(NoStart::Lacks(Lacks::Acp))?,
            can,
        });
    };
    let mut place = place;
    place["sessionId"] = known.as_str().into();
    let method = match able(&met, "/sessionCapabilities/resume") {
        true => "session/resume",
        false => "session/load",
    };
    let loaded = opening.asks(method, &place, opens).await?;
    can.learns(told_of_settings(&loaded.map_err(refused)?));
    Ok(Opened {
        conversation: known.clone(),
        can,
    })
}

fn able(met: &Value, what: &str) -> bool {
    let known = met.pointer(&format!("/agentCapabilities{what}"));
    known.is_some_and(|known| !known.is_null())
}
