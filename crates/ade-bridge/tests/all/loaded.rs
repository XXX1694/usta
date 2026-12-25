use std::fs;
use std::path::PathBuf;

use ade_bridge::{LoadedRules, first_request};
use ade_core::SessionId;
use ade_project::knowledge::{Owner, SeenAs};
use serde_json::json;

use crate::support::{hook, rig};

#[tokio::test]
async fn the_rules_claude_code_names_are_kept_for_the_session_and_do_not_wake_it() {
    let mut rig = rig().await;
    let before = rig
        .told("SessionStart", json!({ "source": "startup" }))
        .await;
    let rows = rig.rows().len();
    for (file, kind, reason) in [
        ("/work/harbor/CLAUDE.md", "Project", "session_start"),
        ("/home/maria/.claude/CLAUDE.md", "User", "session_start"),
        ("/work/harbor/docs/api.md", "Project", "include"),
        ("/work/harbor/web/CLAUDE.md", "Project", "nested_traversal"),
    ] {
        let told = json!({ "file_path": file, "memory_type": kind, "load_reason": reason });
        let body = hook("InstructionsLoaded", told);
        let (status, _) = rig.send("/notify/InstructionsLoaded", &body).await;
        assert_eq!(status, 204);
    }
    rig.quiet().await;
    let after = rig.latest_session();
    assert_eq!(after.agent_status, before.agent_status);
    assert_eq!(rig.rows().len(), rows);
    let seen: Vec<(PathBuf, Owner, SeenAs)> = LoadedRules::at(rig.home.path())
        .of(rig.session.id)
        .into_iter()
        .map(|seen| (seen.file, seen.owner, seen.how))
        .collect();
    let told = |file: &str, owner, how| (PathBuf::from(file), owner, how);
    assert_eq!(
        seen,
        [
            told("/work/harbor/CLAUDE.md", Owner::Project, SeenAs::Begun),
            told("/home/maria/.claude/CLAUDE.md", Owner::Mine, SeenAs::Begun),
            told("/work/harbor/docs/api.md", Owner::Project, SeenAs::Begun),
            told(
                "/work/harbor/web/CLAUDE.md",
                Owner::Project,
                SeenAs::Touched
            ),
        ]
    );
    let another = LoadedRules::at(rig.home.path()).of(SessionId::new());
    assert!(another.is_empty());
}

#[test]
fn only_the_last_start_of_a_session_counts() {
    let home = tempfile::tempdir().unwrap();
    let session = SessionId::new();
    let folder = home.path().join("loaded");
    fs::create_dir_all(&folder).unwrap();
    let line = |at: u64, file: &str, reason: &str| {
        json!({ "at": at, "file_path": file, "memory_type": "Project", "load_reason": reason })
            .to_string()
    };
    let text = [
        line(1_000, "/w/CLAUDE.md", "session_start"),
        line(1_100, "/w/old.md", "session_start"),
        "half a li".to_owned(),
        line(9_000_000, "/w/docs/a.md", "include"),
        line(9_000_010, "/w/CLAUDE.md", "compact"),
        line(9_900_000, "/w/docs/b.md", "include"),
    ]
    .join("\n");
    fs::write(folder.join(format!("{session}.jsonl")), text).unwrap();
    let seen: Vec<(PathBuf, SeenAs)> = LoadedRules::at(home.path())
        .of(session)
        .into_iter()
        .map(|seen| (seen.file, seen.how))
        .collect();
    let told = |file: &str, how| (PathBuf::from(file), how);
    assert_eq!(
        seen,
        [
            told("/w/docs/a.md", SeenAs::Begun),
            told("/w/CLAUDE.md", SeenAs::Begun),
            told("/w/docs/b.md", SeenAs::Touched),
        ]
    );
}

#[test]
fn the_first_answer_of_a_conversation_says_what_everything_weighs() {
    let folder = tempfile::tempdir().unwrap();
    let file = folder.path().join("talk.jsonl");
    let answer = |fresh: u64, sidechain: bool| {
        json!({
            "type": "assistant",
            "isSidechain": sidechain,
            "message": {
                "content": [{ "type": "text", "text": "Hello" }],
                "usage": {
                    "input_tokens": 4,
                    "cache_creation_input_tokens": fresh,
                    "cache_read_input_tokens": 20_000,
                },
            },
        })
        .to_string()
    };
    let user = json!({ "type": "user", "message": { "content": "Hi" } }).to_string();
    let text = [
        user,
        answer(1, true),
        answer(35_000, false),
        answer(90_000, false),
    ]
    .join("\n");
    fs::write(&file, text).unwrap();
    assert_eq!(first_request(&file), Some(55_004));
    fs::write(&file, "").unwrap();
    assert_eq!(first_request(&file), None);
    assert_eq!(first_request(&folder.path().join("none")), None);
}
