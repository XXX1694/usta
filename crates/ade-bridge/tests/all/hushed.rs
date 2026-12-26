#![cfg(unix)]

use std::process::Command;

use ade_core::{BusEvent, TracePayload};
use serde_json::{Value, json};

use crate::checkpoints::{repository, works_in};
use crate::support::{Rig, hook, rig};

const MARK: &str = "USTA_LEAK_7f3a9c";

fn ran(id: &str, command: &str, printed: &str) -> Value {
    json!({
        "tool_name": "Bash",
        "tool_use_id": id,
        "tool_input": { "command": command },
        "tool_response": { "stdout": printed, "stderr": "" },
    })
}

fn has_ended(event: &BusEvent) -> Option<()> {
    let BusEvent::Trace(row) = event else {
        return None;
    };
    let TracePayload::Command { exit_code, .. } = &row.payload else {
        return None;
    };
    exit_code.map(drop)
}

async fn ends(rig: &mut Rig, id: &str, command: &str, printed: &str) {
    let body = hook("PostToolUse", ran(id, command, printed));
    let (status, _) = rig.send("/notify/PostToolUse", &body).await;
    assert_eq!(status, 204);
    rig.until("the end of the command", has_ended).await;
    rig.quiet().await;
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
    ends(&mut rig, "1", "cat .env", &env).await;
    ends(&mut rig, "2", "echo $API_KEY", MARK).await;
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
        ends(&mut rig, "1", command, printed).await;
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
        ends(&mut rig, "1", command, "").await;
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
        ends(&mut rig, "1", command, printed).await;
        let told = all_told(&rig);
        assert!(told.contains("exit_code: Some(0)"), "the command has ended");
        assert!(!told.contains("correct-horse"), "{command}");
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn a_command_ends_in_the_chat_also_when_its_secrets_cannot_be_found_in_time() {
    let mut rig = rig().await;
    let folder = repository();
    std::fs::write(folder.path().join(".env"), "PASS=another-one\n").unwrap();
    works_in(&mut rig, folder.path()).await;
    let git_waits = folder.path().join(".git/info/exclude");
    std::fs::remove_file(&git_waits).ok();
    let made = Command::new("/usr/bin/mkfifo").arg(&git_waits).status();
    assert!(made.unwrap().success());

    let printed = "DB_PASSWORD=correct-horse\n";
    ends(&mut rig, "1", "cat .env", printed).await;
    says(&mut rig, "It is correct-horse.").await;

    let goes_on = std::fs::File::options().write(true).open(&git_waits);
    std::fs::remove_file(&git_waits).unwrap();
    drop(goes_on);
    let told = all_told(&rig);
    assert!(told.contains("exit_code: Some(0)"), "the command has ended");
    assert!(told.contains("It is"), "the chat goes on");
    assert!(!told.contains("correct-horse"), "{told}");
    assert_eq!(rig.bridge.falls().borrow().series(), 0, "nobody hung");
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
    ends(&mut rig, "1", command, printed).await;
    let told = all_told(&rig);
    assert!(told.contains(command) && told.contains(printed), "{told}");
}

async fn told_after(command: &str, printed: &str, files: &[(&str, &str)]) -> String {
    let mut rig = rig().await;
    let folder = repository();
    for (name, text) in files {
        std::fs::write(folder.path().join(name), text).unwrap();
    }
    works_in(&mut rig, folder.path()).await;
    rig.told("PreToolUse", asked("1", command)).await;
    ends(&mut rig, "1", command, printed).await;
    says(&mut rig, &format!("Now I know {MARK}.")).await;
    all_told(&rig)
}

#[tokio::test(flavor = "multi_thread")]
async fn a_value_printed_with_its_name_is_never_told() {
    for (command, printed) in [
        ("printenv", format!("HOME=/Users/dev\nJIRA_TOKEN={MARK}\n")),
        (
            "docker inspect web",
            format!("  \"Env\": [\n    \"DB_PASSWORD={MARK}\",\n"),
        ),
        (
            "heroku config",
            format!("DATABASE:  shop\nDB_PASSWORD:   {MARK}\n"),
        ),
        (
            "cat ~/work/.zshrc.d/keys",
            format!("export JIRA_TOKEN=\"{MARK}\"\n"),
        ),
        (
            "curl shop.example.com/login",
            format!("{{\"ok\":true,\"token\":\"{MARK}\"}}"),
        ),
    ] {
        let told = told_after(command, &printed, &[]).await;
        assert!(told.contains("Now I know"), "the words themselves are told");
        assert!(!told.contains("USTA_LEAK"), "{command}");
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn what_a_keeper_of_secrets_gives_is_never_told() {
    for command in [
        "aws secretsmanager get-secret-value --secret-id shop --output text",
        "op read op://dev/shop/password",
        "echo $JIRA_TOKEN",
        "kubectl get secret shop -o yaml",
    ] {
        let told = told_after(command, &format!("{MARK}\n"), &[]).await;
        assert!(!told.contains("USTA_LEAK"), "{command}");
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn a_private_file_of_one_value_is_never_told() {
    let table = format!("User name,Access key ID,Secret access key\ndev,AKIAEXAMPLE,{MARK}\n");
    for (command, name, text) in [
        ("cat master.key", "master.key", format!("{MARK}\n")),
        ("cat token.txt", "token.txt", MARK.to_owned()),
        ("cat credentials.csv", "credentials.csv", table),
        ("cat .dev.vars", ".dev.vars", format!("API_TOKEN={MARK}\n")),
    ] {
        let mut rig = rig().await;
        let folder = repository();
        std::fs::write(folder.path().join(name), &text).unwrap();
        works_in(&mut rig, folder.path()).await;
        rig.told("PreToolUse", asked("1", command)).await;
        ends(&mut rig, "1", command, &text).await;
        assert!(!all_told(&rig).contains("USTA_LEAK"), "{command}");
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn what_is_no_secret_stays_to_be_read() {
    let env = "AWS_REGION=eu-central-1\nS3_BUCKET=shop-prod-2024\nPORT=3000\n";
    for (command, printed) in [
        (
            "aws s3 ls s3://shop-prod-2024 --region eu-central-1",
            "2026-12-25 receipts-2026.csv",
        ),
        (
            "docker run --env-file .env postgres:16-alpine",
            "listening on 5432, version 16.2-r1",
        ),
        ("node --env-file=.env server.js", "ready in shop-prod-2024"),
        (
            "cat src/login.ts",
            "  password: string;\n  token: getToken(),",
        ),
        (
            "ssh -i id_ed25519 dev@shop.example.com uptime",
            "up 3 days, 2:14",
        ),
    ] {
        let told = told_after(command, printed, &[(".env", env)]).await;
        let printed = format!("{printed:?}");
        assert!(told.contains(command), "{command}");
        assert!(
            told.contains(printed.trim_matches('"')),
            "{command}: {told}"
        );
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn a_card_shows_the_person_what_they_allow() {
    let mut rig = rig().await;
    let folder = repository();
    let env = format!("S3_BUCKET=shop-prod-2024\nAPI_KEY={MARK}\n");
    std::fs::write(folder.path().join(".env"), env).unwrap();
    works_in(&mut rig, folder.path()).await;
    let command = format!("aws s3 rm s3://shop-prod-2024 --recursive # {MARK}");
    rig.told("UserPromptSubmit", json!({ "prompt": "Clean .env" }))
        .await;
    rig.told("PreToolUse", asked("1", "ls .env")).await;
    let (_answer, card) = rig
        .asks(json!({ "tool_name": "Bash", "tool_input": { "command": command } }))
        .await;
    let card = format!("{card:?}");
    assert!(card.contains("s3://shop-prod-2024"), "{card}");
    assert!(!card.contains("USTA_LEAK"), "{card}");
}
