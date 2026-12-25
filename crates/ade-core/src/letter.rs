use ade_words::{self as say, Told, Tongue, said_in};
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::deeds;
use crate::ids::EventId;
use crate::trace::{ToolStatus, TraceEvent, TraceKind, TracePayload};

pub const SEND_MESSAGE: &str = "SendMessage";
const MAIN: [&str; 2] = ["main", "team-lead"];
const CLAUDE: &str = "claude";
const NOT_SENT: &str = "It was not sent";

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "is", rename_all = "snake_case")]
pub enum Delivery {
    #[default]
    Unknown,
    Queued,
    Woke,
    Arrived,
    Lost {
        why: String,
    },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Letter {
    pub to: String,
    pub member: Option<EventId>,
    pub reached: Option<String>,
    pub stranger: Option<String>,
    pub line: String,
    pub text: String,
    pub delivery: Delivery,
}

fn text<'a>(value: &'a Value, key: &str) -> Option<&'a str> {
    let found = value.get(key).and_then(Value::as_str);
    found.filter(|text| !text.trim().is_empty())
}

fn first_line(text: &str) -> &str {
    let mut lines = text.lines().map(str::trim);
    lines.find(|line| !line.is_empty()).unwrap_or_default()
}

impl Delivery {
    pub fn of(response: &Value) -> Self {
        let told = |key: &str| response.get(key).and_then(Value::as_bool);
        let woke = || {
            let ids = ["resumedAgentId", "revivedAgentId"];
            ids.into_iter().any(|key| text(response, key).is_some())
        };
        match told("success") {
            Some(false) => Delivery::lost(text(response, "message").unwrap_or_default()),
            _ if woke() => Delivery::Woke,
            _ if told("queuedForAgent") == Some(true) => Delivery::Queued,
            Some(true) => Delivery::Arrived,
            None => Delivery::Unknown,
        }
    }

    pub fn lost(why: &str) -> Self {
        let why = first_line(why);
        Delivery::Lost {
            why: if why.is_empty() { NOT_SENT } else { why }.to_owned(),
        }
    }

    pub fn is_lost(&self) -> bool {
        matches!(self, Delivery::Lost { .. })
    }
}

pub fn agent_reached(response: &Value) -> Option<&str> {
    text(response, "resumedAgentId").or_else(|| text(response.get("pin")?, "id"))
}

pub fn line_of(input: &Value) -> &str {
    let said = || first_line(text(input, "message").unwrap_or_default());
    text(input, "summary").map_or_else(said, first_line)
}

pub fn is_the_main_agent(to: &str) -> bool {
    MAIN.contains(&to)
}

pub(crate) fn shown(who: &str) -> &str {
    let nameless: [fn() -> &'static str; 2] = [say::labels::the_main_agent, say::labels::an_agent];
    let mut nameless = nameless.into_iter();
    let known = nameless.find(|named| said_in(Tongue::English, *named) == who);
    known.map_or(who, |named| named())
}

pub fn addressee(to: &str) -> &str {
    if is_the_main_agent(to) {
        say::labels::the_main_agent()
    } else if to.is_empty() || deeds::is_an_id(to) {
        say::labels::an_agent()
    } else {
        to
    }
}

fn sender_of(event: &TraceEvent) -> String {
    match event.agent.as_str() {
        CLAUDE => String::new(),
        sender => sender.to_owned(),
    }
}

impl Letter {
    pub fn of(event: &TraceEvent) -> Option<Self> {
        match &event.payload {
            TracePayload::Letter {
                to,
                member,
                text,
                delivery,
            } => Some(Self {
                to: to.clone(),
                member: *member,
                reached: None,
                stranger: None,
                line: event.summary.clone(),
                text: text.clone(),
                delivery: delivery.clone(),
            }),
            TracePayload::Tool {
                tool,
                input,
                output,
                status,
            } if tool == SEND_MESSAGE => Some(Self::of_a_tool(input, output.as_deref(), *status)),
            TracePayload::Text { text }
                if event.kind == TraceKind::Subagent
                    && event.is_about(&Told::MessageFromASubagent) =>
            {
                Some(Self {
                    to: MAIN[0].to_owned(),
                    member: None,
                    reached: None,
                    stranger: event.parent_id.is_none().then(|| sender_of(event)),
                    line: first_line(text).to_owned(),
                    text: text.clone(),
                    delivery: Delivery::Arrived,
                })
            }
            _ => None,
        }
    }

    fn of_a_tool(input: &Value, output: Option<&str>, status: ToolStatus) -> Self {
        let said = output.unwrap_or_default();
        let response: Value = serde_json::from_str(said).unwrap_or_default();
        Self {
            to: text(input, "to").unwrap_or_default().to_owned(),
            member: None,
            reached: agent_reached(&response).map(str::to_owned),
            stranger: None,
            line: line_of(input).to_owned(),
            text: text(input, "message").unwrap_or_default().to_owned(),
            delivery: match status {
                ToolStatus::Failed => Delivery::lost(said),
                _ => Delivery::of(&response),
            },
        }
    }

    pub fn is_for_the_main_agent(&self) -> bool {
        self.member.is_none() && is_the_main_agent(&self.to)
    }
}
