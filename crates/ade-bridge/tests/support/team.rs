use ade_core::team::Member;
use ade_core::{Party, Picture, Teams, WordKind};
use serde_json::{Value, json};

use super::Rig;

pub const A: &str = "a0000000000000001";
pub const B: &str = "a0000000000000002";

pub fn picture(rig: &Rig) -> Picture {
    let teams = Teams::from_events(&rig.rows());
    assert_eq!(teams.all().len(), 1);
    teams.latest().unwrap().picture(ade_core::time::now())
}

pub fn member<'a>(picture: &'a Picture, agent: &str) -> &'a Member {
    let mut members = picture.members.iter();
    members.find(|it| it.agent_id() == Some(agent)).unwrap()
}

pub fn told(picture: &Picture) -> Vec<(WordKind, String, String)> {
    let named = |party: &Party| match party {
        Party::You => "you".to_owned(),
        Party::Main => "main".to_owned(),
        Party::Stranger(name) => format!("{name}?"),
        Party::Member(key) => match picture.member(*key).unwrap().agent_id() {
            Some(A) => "A".to_owned(),
            Some(B) => "B".to_owned(),
            other => format!("{other:?}"),
        },
    };
    let words = picture.words.iter();
    words
        .map(|word| (word.kind, named(&word.from), named(&word.to)))
        .collect()
}

pub fn expected(words: &[(WordKind, &str, &str)]) -> Vec<(WordKind, String, String)> {
    let words = words.iter();
    words
        .map(|(kind, from, to)| (*kind, (*from).to_owned(), (*to).to_owned()))
        .collect()
}

pub fn launch(id: &str, input: Value) -> Value {
    json!({ "tool_name": "Agent", "tool_use_id": id, "tool_input": input })
}

pub fn launched(id: &str, input: Value, agent: &str) -> Value {
    let mut body = launch(id, input);
    body["tool_response"] =
        json!({ "isAsync": true, "status": "async_launched", "agentId": agent });
    body
}

pub fn stopped(said: &str) -> Value {
    json!({ "last_assistant_message": said, "background_tasks": [] })
}

pub fn note(agent: &str, call: &str, tokens: u64) -> String {
    format!(
        "<task-notification>\n<task-id>{agent}</task-id>\n<tool-use-id>{call}</tool-use-id>\n\
         <status>completed</status>\n<summary>Agent \"Port it\" finished</summary>\n\
         <result>Ported.</result>\n<usage><subagent_tokens>{tokens}</subagent_tokens>\
         <tool_uses>4</tool_uses><duration_ms>12574</duration_ms></usage>\n</task-notification>"
    )
}
