#![cfg(unix)]

use serde_json::{Value, json};

use crate::checkpoints::{repository, works_in};
use crate::support::{Rig, rig};

const MARK: &str = "USTA_LEAK_7f3a9c";

fn ran(id: &str, command: &str, printed: &str) -> Value {
    json!({
        "tool_name": "Bash",
        "tool_use_id": id,
        "tool_input": { "command": command },
        "tool_response": { "stdout": printed, "stderr": "" },
    })
}

#[tokio::test(flavor = "multi_thread")]
async fn what_a_command_prints_of_a_private_file_is_never_told() {
    let mut rig = rig().await;
    let folder = repository();
    std::fs::write(folder.path().join(".gitignore"), ".env\n").unwrap();
    works_in(&mut rig, folder.path()).await;
    rig.told("UserPromptSubmit", json!({ "prompt": "Look around" }))
        .await;
    let env = format!("API_KEY={MARK}\n");
    std::fs::write(folder.path().join(".env"), &env).unwrap();
    rig.told("PostToolUse", ran("1", "cat .env", &env)).await;
    rig.told("PostToolUse", ran("2", "echo $API_KEY", MARK))
        .await;
    let read = json!({
        "tool_name": "Read",
        "tool_use_id": "3",
        "tool_input": { "file_path": folder.path().join(".env") },
        "tool_response": { "file": { "content": env } },
    });
    rig.told("PostToolUse", read).await;
    let said = json!({ "last_assistant_message": format!("The key is {MARK}.") });
    rig.told("Stop", said).await;

    let told = format!("{:?}", rig.seen);
    assert!(told.contains("cat .env"), "the command itself is told");
    assert!(!told.contains("USTA_LEAK"), "the key is told");
}

fn asked(id: &str, command: &str) -> Value {
    json!({
        "tool_name": "Bash",
        "tool_use_id": id,
        "tool_input": { "command": command },
    })
}

async fn says(rig: &mut Rig, text: &str) {
    rig.told("Stop", json!({ "last_assistant_message": text }))
        .await;
}

fn all_told(rig: &Rig) -> String {
    format!("{:?}", rig.seen)
}

#[tokio::test(flavor = "multi_thread")]
async fn a_private_file_of_another_folder_is_never_told_either() {
    let work = tempfile::tempdir().unwrap();
    let work = work.path().canonicalize().unwrap();
    let (mine, shop, cloud) = (work.join("a/b"), work.join("shop"), work.join(".aws"));
    for folder in [&mine, &shop, &cloud] {
        std::fs::create_dir_all(folder).unwrap();
    }
    let env = "DB_PASSWORD=correct-horse\n";
    std::fs::write(shop.join(".env"), env).unwrap();
    std::fs::write(shop.join(".env.local"), "PIN=battery-staple\n").unwrap();
    let credentials = "[default]\naws_secret_access_key = wJalrXUt/nFEMI\n";
    std::fs::write(cloud.join("credentials"), credentials).unwrap();
    let whole = format!("cat {}", cloud.join("credentials").display());
    for (command, printed, secret) in [
        ("cat ../../shop/.env", env, "correct-horse"),
        ("cd ../../shop && cat .env", env, "correct-horse"),
        (
            "cat ../../shop/.env*",
            "PIN=battery-staple\n",
            "battery-staple",
        ),
        (&*whole, credentials, "wJalrXUt/nFEMI"),
    ] {
        let mut rig = rig().await;
        works_in(&mut rig, &mine).await;
        rig.told("PreToolUse", asked("1", command)).await;
        rig.told("PostToolUse", ran("1", command, printed)).await;
        says(&mut rig, &format!("It says {secret}.")).await;
        let told = all_told(&rig);
        assert!(told.contains("It says"), "the words themselves are told");
        assert!(!told.contains(secret), "{command} told {secret}");
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn what_is_written_into_a_private_file_is_never_told() {
    for command in [
        "echo \"PASS=correct-horse\" >> .env",
        "echo PASS=correct-horse >> .env",
        "printf 'NAME=shop\\nPASS=correct-horse\\n' > .env",
        "cat > .env <<EOF\nNAME=shop\nPASS=correct-horse\nEOF",
    ] {
        let mut rig = rig().await;
        let folder = repository();
        works_in(&mut rig, folder.path()).await;
        rig.told("PreToolUse", asked("1", command)).await;
        rig.told("PostToolUse", ran("1", command, "")).await;
        says(&mut rig, "The password is correct-horse.").await;
        let told = all_told(&rig);
        assert!(told.contains(".env"), "the command itself is told");
        assert!(!told.contains("correct-horse"), "{command}");
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn a_private_file_nobody_here_can_read_hides_what_was_printed() {
    let env = "DB_PASSWORD=correct-horse\n";
    for (command, printed) in [
        ("ssh shop.example.com cat /srv/shop/.env", env),
        ("docker exec web cat .env", env),
        ("cat \"$PLACE/.env\" | cut -d= -f2", "correct-horse\n"),
        ("git show HEAD~3:.env", env),
    ] {
        let mut rig = rig().await;
        let folder = repository();
        std::fs::write(folder.path().join(".env"), "DB_PASSWORD=another-one\n").unwrap();
        works_in(&mut rig, folder.path()).await;
        rig.told("PreToolUse", asked("1", command)).await;
        rig.told("PostToolUse", ran("1", command, printed)).await;
        let told = all_told(&rig);
        assert!(told.contains("exit_code: Some(0)"), "the command has ended");
        assert!(!told.contains("correct-horse"), "{command}");
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn a_command_that_only_names_a_private_file_keeps_its_words() {
    let mut rig = rig().await;
    let folder = repository();
    std::fs::write(
        folder.path().join(".env"),
        "PORT=3000\nPASS=correct-horse\n",
    )
    .unwrap();
    works_in(&mut rig, folder.path()).await;
    let command = "node --env-file=.env server.js";
    let printed = "listening on 3000, version 1.4.2-rc1";
    rig.told("PreToolUse", asked("1", command)).await;
    rig.told("PostToolUse", ran("1", command, printed)).await;
    let told = all_told(&rig);
    assert!(told.contains(command) && told.contains(printed), "{told}");
}
