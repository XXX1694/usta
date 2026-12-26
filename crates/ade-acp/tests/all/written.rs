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
    let card = rig.card().await;
    rig.answers(&card, PermissionDecision::AllowOnce);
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

#[tokio::test]
async fn a_file_outside_the_project_is_read_only_after_a_yes() {
    let mut rig = Rig::stands().await;
    let outside = rig.folder.parent().unwrap().join("key.txt");
    std::fs::write(&outside, SECRET).unwrap();
    std::os::unix::fs::symlink(&outside, rig.folder.join("link.txt")).unwrap();
    let was_told = |rig: &Rig| {
        let notes = std::fs::read_to_string(&rig.notes).unwrap();
        notes.matches(SECRET).count()
    };
    let talk = rig.talks("as_told");
    talk.says("read cart.rs");
    rig.rests().await;
    assert!(
        rig.rows_of(TraceKind::Permission).is_empty(),
        "its own file"
    );
    for path in [outside.display().to_string(), "link.txt".to_owned()] {
        talk.says(format!("read {path}"));
        let card = rig.card().await;
        rig.answers(&card, PermissionDecision::Deny);
        rig.rests().await;
        assert_eq!(was_told(&rig), 0, "{path}");
    }
    let twice = format!("read {}\nread link.txt", outside.display());
    talk.says(twice);
    let card = rig.card().await;
    rig.answers(&card, PermissionDecision::AllowOnce);
    rig.rests().await;
    assert_eq!(was_told(&rig), 2, "one yes is enough for one turn");
    assert_eq!(rig.rows_of(TraceKind::Permission).len(), 3);
    talk.says("read link.txt");
    let card = rig.card().await;
    rig.answers(&card, PermissionDecision::Deny);
    rig.rests().await;
    assert_eq!(was_told(&rig), 2, "and none is left for the next");
}

#[tokio::test]
async fn a_link_to_a_file_outside_that_is_not_there_yet_asks_about_that_place() {
    let mut rig = Rig::stands().await;
    let outside = rig.folder.parent().unwrap().join("later.txt");
    std::os::unix::fs::symlink(&outside, rig.folder.join("notes.txt")).unwrap();
    let talk = rig.talks("as_told");
    for decision in [PermissionDecision::Deny, PermissionDecision::AllowOnce] {
        talk.says("write notes.txt hello");
        let card = rig.card().await;
        assert!(!outside.exists(), "nothing is written before a yes");
        let TracePayload::Permission { detail, .. } = &card.payload else {
            panic!("{card:?}");
        };
        assert_eq!(*detail, outside.display().to_string(), "where it leads");
        rig.answers(&card, decision);
        rig.rests().await;
        assert_eq!(outside.exists(), decision == PermissionDecision::AllowOnce);
    }
}
