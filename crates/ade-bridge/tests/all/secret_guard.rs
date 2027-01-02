#![cfg(unix)]

use std::path::Path;

use ade_core::{BusEvent, TracePayload};
use serde_json::{Value, json};

use crate::checkpoints::repository;
use crate::support::{Rig, post, rig};

async fn asked(rig: &Rig, folder: &Path, command: &str) -> Option<String> {
    let body = json!({
        "hook_event_name": "PreToolUse",
        "session_id": "6020c294-1a2b-4c3d-8e9f-001122334455",
        "cwd": folder,
        "permission_mode": "default",
        "tool_name": "Bash",
        "tool_use_id": "toolu_git",
        "tool_input": { "command": command },
    });
    let (port, token) = (rig.bridge.port().unwrap(), rig.bridge.token());
    let session = rig.session.id.to_string();
    let path = "/ask/PreToolUse";
    let (status, told) = post(port, path, Some(&token), Some(&session), &body.to_string()).await;
    assert!(status < 300, "{status} {told}");
    let told: Value = serde_json::from_str(&told).unwrap_or_default();
    let output = &told["hookSpecificOutput"];
    (output["permissionDecision"] == "ask").then(|| {
        output["permissionDecisionReason"]
            .as_str()
            .unwrap()
            .to_owned()
    })
}

#[tokio::test(flavor = "multi_thread")]
async fn an_agent_that_commits_the_env_asks_first() {
    let rig = rig().await;
    let folder = repository();
    let shop = folder.path();
    std::fs::write(shop.join("cart.rs"), "two\n").unwrap();
    let everything = "git add -A && git commit -m 'Add a cart'";
    assert_eq!(asked(&rig, shop, everything).await, None);

    std::fs::write(shop.join(".env"), "KEY=USTA_LEAK_7f3a9c\n").unwrap();
    let said = asked(&rig, shop, everything).await.unwrap();
    assert!(
        said.starts_with(".env may hold passwords or keys"),
        "{said}"
    );
    assert!(!said.contains("USTA_LEAK"), "{said}");
    assert!(asked(&rig, shop, "git add .env").await.is_some());
    let both = asked(&rig, shop, "git add .env && git push -f origin main").await;
    let both = both.unwrap();
    assert!(
        both.starts_with(".env may hold passwords or keys"),
        "{both}"
    );
    assert!(
        both.contains("overwrite a branch"),
        "the other reason is told too: {both}"
    );
    for harmless in ["git add cart.rs", "git commit -am 'A cart'", "git status"] {
        assert_eq!(asked(&rig, shop, harmless).await, None, "{harmless}");
    }

    let staged = std::process::Command::new("git")
        .args(["add", ".env"])
        .current_dir(shop)
        .status()
        .unwrap();
    assert!(staged.success());
    assert!(asked(&rig, shop, "git commit -m 'A cart'").await.is_some());

    std::fs::write(shop.join(".gitignore"), ".env\n").unwrap();
    let unstaged = std::process::Command::new("git")
        .args(["rm", "--cached", "--quiet", ".env"])
        .current_dir(shop)
        .status()
        .unwrap();
    assert!(unstaged.success());
    let ignored = asked(&rig, shop, everything).await;
    assert_eq!(ignored, None, "git leaves it out by itself");
    for forced in ["git add -f .env && git commit -m env", "git add -Af"] {
        assert!(asked(&rig, shop, forced).await.is_some(), "{forced}");
    }
    let elsewhere = tempfile::tempdir().unwrap();
    let there = |command: &str| format!("cd '{}' && {command}", shop.display());
    let forced = there("git add -f .env");
    assert!(asked(&rig, elsewhere.path(), &forced).await.is_some());
    std::fs::remove_file(shop.join(".gitignore")).unwrap();
    std::fs::create_dir_all(shop.join("web")).unwrap();
    let whole = shop.canonicalize().unwrap().display().to_string();
    let whole = format!("git add {whole}");
    for wide in ["git add ./", "git add :/", "cd web && git add ..", &whole] {
        let command = format!("{wide} && git commit -m 'A cart'");
        assert!(asked(&rig, shop, &command).await.is_some(), "{wide}");
    }
    let beside = asked(&rig, shop, "cd web && git add ./").await;
    assert_eq!(beside, None, "the folder beside holds no secret");
    let everything = there(everything);
    assert!(asked(&rig, elsewhere.path(), &everything).await.is_some());
}

#[tokio::test(flavor = "multi_thread")]
async fn the_card_names_the_private_file_and_not_what_is_in_it() {
    let mut rig = rig().await;
    let folder = repository();
    std::fs::create_dir(folder.path().join("web")).unwrap();
    std::fs::write(folder.path().join("web/.env"), "KEY=USTA_LEAK_7f3a9c\n").unwrap();
    for (command, named) in [
        ("git add -A && git commit -m 'Add a cart'", Some("web/.env")),
        ("git status", None),
    ] {
        let body = json!({
            "hook_event_name": "PermissionRequest",
            "session_id": "6020c294-1a2b-4c3d-8e9f-001122334455",
            "cwd": folder.path(),
            "tool_name": "Bash",
            "tool_input": { "command": command },
            "permission_suggestions": [],
        });
        let (port, token) = (rig.bridge.port().unwrap(), rig.bridge.token());
        let (session, body) = (rig.session.id.to_string(), body.to_string());
        let answer = tokio::spawn(async move {
            let path = "/ask/PermissionRequest";
            post(port, path, Some(&token), Some(&session), &body).await
        });
        let payload = rig
            .until("the card of the commit", |event| match event {
                BusEvent::Trace(row) => match &row.payload {
                    TracePayload::Permission { detail, .. } if detail.contains(command) => {
                        Some(row.payload.clone())
                    }
                    _ => None,
                },
                _ => None,
            })
            .await;
        let TracePayload::Permission { asked, .. } = &payload else {
            unreachable!("a card was waited for");
        };
        let wish = asked
            .as_ref()
            .and_then(|asked| asked.wish.as_ref())
            .unwrap();
        assert_eq!(wish.private(), named, "{command}");
        assert_eq!(wish.may_be_allowed_beside_the_chat(), named.is_none());
        assert!(!format!("{payload:?}").contains("USTA_LEAK"));
        answer.abort();
    }
}
