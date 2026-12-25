use std::time::Duration;

use ade_core::guard::{self, Kind};
use ade_core::{Asked, TaskSession, TracePayload};
use serde_json::{Value, json};

use crate::own_process::ran_in_its_own_process;
use crate::support::{Rig, bash, by, rig};

const MERGES: &str = "cd app && gh pr merge 5";

async fn on_its_branch() -> Rig {
    let mut rig = rig().await;
    tokio::time::sleep(Duration::from_millis(5)).await;
    let own = |session: &mut TaskSession| {
        session.branch = Some("work".to_owned());
        session.slot = Some(1);
        session.touch();
    };
    own(&mut rig.session);
    rig.bus.publish_session(rig.session.clone());
    rig.quiet().await;
    rig
}

async fn answer(rig: &Rig, call: Value) -> Option<Value> {
    let (status, body) = rig.hold("PreToolUse", call).await.unwrap();
    match status {
        204 => None,
        200 => {
            let body: Value = serde_json::from_str(&body).unwrap();
            Some(body["hookSpecificOutput"].clone())
        }
        status => panic!("{status}: {body}"),
    }
}

fn is_a_question(answer: Option<&Value>) -> bool {
    answer.is_some_and(|answer| answer["permissionDecision"] == "ask")
}

#[tokio::test(flavor = "multi_thread")]
async fn what_cannot_be_undone_is_asked_about_whoever_wants_it() {
    let rig = on_its_branch().await;
    let command = bash("toolu_1", MERGES);
    let monitor = json!({
        "tool_name": "Monitor",
        "tool_use_id": "toolu_2",
        "tool_input": { "command": "gh pr merge 5" },
    });
    let helper = by("agent-7", bash("toolu_3", MERGES));
    for call in [command, monitor, helper] {
        let told = answer(&rig, call).await;
        assert!(is_a_question(told.as_ref()), "{told:?}");
        let told = told.unwrap();
        assert_eq!(told["hookEventName"], "PreToolUse");
        let reason = told["permissionDecisionReason"].as_str().unwrap();
        assert!(reason.contains("merge a pull request"), "{reason}");
    }
    let quiet = [
        "gh pr view 5",
        "git push -f origin work",
        "echo 'gh pr merge 5'",
    ];
    for command in quiet {
        let told = answer(&rig, bash("toolu_4", command)).await;
        assert!(!is_a_question(told.as_ref()), "{command}: {told:?}");
    }
    let told = answer(&rig, bash("toolu_5", "git push -f origin main")).await;
    assert!(is_a_question(told.as_ref()), "{told:?}");
}

fn asked(payload: &TracePayload) -> &Asked {
    match payload {
        TracePayload::Permission {
            asked: Some(asked), ..
        } => asked,
        _ => panic!("not a permission"),
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn the_card_knows_that_the_guard_asks() {
    let mut rig = on_its_branch().await;
    let (_waiting, card) = rig.asks(bash("toolu_1", MERGES)).await;
    let wish = asked(&card.payload).wish.clone().unwrap();
    assert_eq!(wish.guard(), Some(Kind::Final));
    assert!(!wish.may_be_allowed_for_good());
    rig.allows(&card);

    let (_waiting, card) = rig.asks(bash("toolu_2", "npm install a")).await;
    let wish = asked(&card.payload).wish.clone().unwrap();
    assert_eq!(wish.guard(), None);
    rig.allows(&card);
}

#[test]
fn a_guard_that_is_turned_off_asks_nothing() {
    if ran_in_its_own_process() {
        return;
    }
    guard::turn(false);
    let runtime = tokio::runtime::Runtime::new().unwrap();
    let told = runtime.block_on(async {
        let rig = on_its_branch().await;
        answer(&rig, bash("toolu_1", MERGES)).await
    });
    assert!(!is_a_question(told.as_ref()), "{told:?}");
}
