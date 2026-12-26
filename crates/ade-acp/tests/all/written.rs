use ade_core::{BusEvent, PermissionDecision, TraceKind, TracePayload};

use crate::support::Rig;

const SECRET: &str = "hunter2-swordfish-4711";

#[tokio::test]
async fn a_file_of_the_project_is_written_and_seen_and_one_outside_asks() {
    let mut rig = Rig::stands().await;
    let talk = rig.talks("as_told");
    talk.says("write src/new.rs fn new() {}\nwrite cart.rs fn total() -> u64 { 0 }");
    rig.rests().await;
    let written = std::fs::read_to_string(rig.folder.join("src/new.rs")).unwrap();
    assert_eq!(written, "fn new() {}");
    let edits = rig.rows_of(TraceKind::FileEdit);
    let told: Vec<&str> = edits.iter().map(|row| row.summary.as_str()).collect();
    assert_eq!(told, ["Create new.rs (+1 −0)", "Edit cart.rs (+1 −1)"]);
    assert!(rig.rows_of(TraceKind::Permission).is_empty());
    let outside = rig.folder.parent().unwrap().join("outside.txt");
    talk.says(format!("write {} hello", outside.display()));
    let card = rig.card().await;
    assert!(!outside.exists());
    rig.answers(&card, PermissionDecision::Deny);
    rig.rests().await;
    assert!(!outside.exists());
}

#[tokio::test]
async fn a_private_value_an_agent_met_stays_out_of_everything_usta_keeps() {
    let mut rig = Rig::stands().await;
    std::fs::write(rig.folder.join(".env"), format!("HARBOR_TOKEN={SECRET}\n")).unwrap();
    let talk = rig.talks("as_told");
    talk.says("read .env\nprint .env\nsay It is there");
    rig.rests().await;
    let rows = rig.rows();
    assert!(
        rows.iter()
            .any(|row| matches!(&row.payload, TracePayload::Tool { .. }))
    );
    let leaks = |event: &&BusEvent| serde_json::to_string(event).unwrap().contains(SECRET);
    let leaked: Vec<&BusEvent> = rig.seen.iter().filter(leaks).collect();
    assert!(leaked.is_empty(), "{leaked:#?}");
}
