use std::process::Command;

use ade_acp::{Lacks, Over};

use crate::support::{Rig, over};

fn says(script: &str) -> Command {
    let mut command = Command::new("/bin/sh");
    command.args(["-c", script]);
    command
}

async fn lacks(command: Command) -> Lacks {
    let rig = Rig::stands().await;
    match over(&rig.runs(command, None)).await {
        Over::Lacks(lacks) => lacks,
        other => panic!("{other:?}"),
    }
}

#[tokio::test]
async fn an_agent_of_another_version_and_one_without_a_sign_in_are_told_apart() {
    let rig = Rig::stands().await;
    let newer = rig.talks("v2");
    assert_eq!(over(&newer).await, Over::Lacks(Lacks::Protocol(2)));
    let signed_out = rig.talks("no_login");
    assert_eq!(over(&signed_out).await, Over::Lacks(Lacks::SignIn));
}

#[tokio::test]
async fn a_program_that_cannot_begin_says_what_is_missing() {
    assert_eq!(lacks(Command::new("/nowhere/gemini")).await, Lacks::Program);
    let old = "echo 'Unknown argument: acp' >&2; exit 1";
    assert_eq!(lacks(says(old)).await, Lacks::Update);
    let node = "echo 'env: node: No such file or directory' >&2; exit 127";
    assert_eq!(lacks(says(node)).await, Lacks::Node);
    let odd = "echo 'no space left' >&2; exit 4";
    assert_eq!(
        lacks(says(odd)).await,
        Lacks::Unknown("no space left".to_owned())
    );
}
