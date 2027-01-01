use std::time::Duration;

use ade_bridge::Bridge;
use ade_core::{EventBus, TaskSession};
use tokio::io::{AsyncBufReadExt as _, BufReader, DuplexStream, Lines};
use tokio::time::timeout;

use super::*;
use crate::deed::By;
use crate::link::Link;
use crate::shell::Shells;

const PATIENCE: Duration = Duration::from_secs(60);

async fn heard(by_the_agent: &mut Lines<BufReader<DuplexStream>>) -> Value {
    let line = timeout(PATIENCE, by_the_agent.next_line()).await;
    serde_json::from_str(&line.unwrap().unwrap().unwrap()).unwrap()
}

#[tokio::test]
async fn who_waits_for_the_end_of_a_command_hears_of_it_when_its_row_has_ended() {
    let home = tempfile::tempdir().unwrap();
    let bus = EventBus::default();
    let bridge = Bridge::start_with(home.path(), bus.clone(), "/bin/sh");
    let bridge = bridge.await.unwrap();
    let session = TaskSession::new("New session", "", home.path());
    bus.publish_session(session.clone());
    let (ours, theirs) = tokio::io::duplex(4096);
    let (reads, writes) = tokio::io::split(ours);
    let (link, _words) = Link::over(reads, writes);
    let mut by_the_agent = BufReader::new(theirs).lines();
    let by = By {
        whose: "pretend".to_owned(),
        at: home.path().to_owned(),
        titles_are_commands: false,
    };
    let speaker = bridge.speaker(session.id);
    let mut life = Life::stands(link, speaker, by, "talk".to_owned(), Shells::default());

    let run: Run = serde_json::from_value(json!({ "command": "echo built" })).unwrap();
    let run = run.of(home.path());
    let call = ToolCall {
        tool_name: "Bash".to_owned(),
        tool_input: json!({ "command": run.line() }),
        tool_use_id: Some("run-1".to_owned()),
        ..ToolCall::default()
    };
    life.runs(&json!(1), &run, Some(call));
    let made = heard(&mut by_the_agent).await;
    let name = made["result"]["terminalId"].as_str().unwrap().to_owned();
    let mut end = life.shells.end_of(&name).unwrap();
    let status = end.wait_for(Option::is_some).await.unwrap().unwrap();
    assert!(
        life.rows.contains_key(&name),
        "nobody has ended the row yet"
    );

    life.is_done(Errand::Told(name, json!(2), status)).await;
    assert!(life.rows.is_empty(), "the row ends before the agent hears");
    let told = heard(&mut by_the_agent).await;
    assert_eq!(told["id"], 2);
    assert_eq!(told["result"]["exitCode"], 0);
}
