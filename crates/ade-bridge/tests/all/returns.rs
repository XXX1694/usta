#![cfg(unix)]

use std::fs::{self, File};
use std::path::Path;
use std::time::Duration;

use ade_core::CheckpointNews;
use serde_json::json;

use crate::checkpoints::{asks, news, repository, taken, wants, works_in};
use crate::support::{Rig, hook, rig, stop};

fn holds_the_points(folder: &Path) -> File {
    let lock = File::create(folder.join(".git/usta/checkpoints.lock")).unwrap();
    lock.lock().unwrap();
    lock
}

async fn a_point_and_a_later_change(rig: &mut Rig, folder: &Path) -> String {
    works_in(rig, folder).await;
    asks(rig, "Add coupons").await;
    let point = taken(rig).await;
    rig.told("UserPromptSubmit", json!({ "prompt": "Add coupons" }))
        .await;
    rig.told("Stop", stop("Done.", &[])).await;
    fs::write(folder.join("cart.rs"), "two\n").unwrap();
    wants(rig, &point.id);
    let went = after_the_snapshots(rig).await;
    assert!(matches!(went, CheckpointNews::WentBack(_)), "{went:?}");
    fs::write(folder.join("cart.rs"), "three\n").unwrap();
    rig.quiet().await;
    point.id
}

async fn after_the_snapshots(rig: &mut Rig) -> CheckpointNews {
    loop {
        match news(rig).await {
            CheckpointNews::Taken(_) => {}
            other => return other,
        }
    }
}

fn is_refused(news: &CheckpointNews) -> bool {
    matches!(news, CheckpointNews::Refused { reason } if reason.contains("still at work"))
}

#[tokio::test(flavor = "multi_thread")]
async fn a_return_that_waited_does_not_go_under_an_agent_that_began() {
    let mut rig = rig().await;
    let folder = repository();
    let point = a_point_and_a_later_change(&mut rig, folder.path()).await;
    let cart = folder.path().join("cart.rs");

    let lock = holds_the_points(folder.path());
    let snapshot = rig.hold("UserPromptSubmit", json!({ "prompt": "Look around" }));
    tokio::time::sleep(Duration::from_millis(300)).await;
    wants(&rig, &point);
    rig.quiet().await;
    rig.told("UserPromptSubmit", json!({ "prompt": "Look around" }))
        .await;
    fs::write(&cart, "four, by the agent\n").unwrap();
    drop(lock);

    let told = after_the_snapshots(&mut rig).await;
    assert!(is_refused(&told), "{told:?}");
    assert_eq!(fs::read_to_string(&cart).unwrap(), "four, by the agent\n");
    assert!(snapshot.await.unwrap().0 < 300);
}

#[tokio::test(flavor = "multi_thread")]
async fn a_message_that_came_while_a_return_waits_calls_it_off() {
    let mut rig = rig().await;
    let folder = repository();
    let point = a_point_and_a_later_change(&mut rig, folder.path()).await;
    let cart = folder.path().join("cart.rs");

    let lock = holds_the_points(folder.path());
    let first = rig.hold("UserPromptSubmit", json!({ "prompt": "Look around" }));
    tokio::time::sleep(Duration::from_millis(300)).await;
    wants(&rig, &point);
    rig.quiet().await;
    let body = hook("UserPromptSubmit", json!({ "prompt": "And go on" }));
    let (status, _) = rig.send("/ask/UserPromptSubmit", &body).await;
    assert!(status < 300, "the message does not wait for ever");
    fs::write(&cart, "four, by the agent\n").unwrap();
    drop(lock);

    let told = after_the_snapshots(&mut rig).await;
    assert!(is_refused(&told), "{told:?}");
    assert_eq!(fs::read_to_string(&cart).unwrap(), "four, by the agent\n");
    assert!(first.await.unwrap().0 < 300);
}

#[tokio::test(flavor = "multi_thread")]
async fn a_message_waits_for_a_return_that_has_begun() {
    let mut rig = rig().await;
    let folder = repository();
    let point = a_point_and_a_later_change(&mut rig, folder.path()).await;
    let cart = folder.path().join("cart.rs");

    let lock = holds_the_points(folder.path());
    wants(&rig, &point);
    rig.quiet().await;
    let asked = rig.hold("UserPromptSubmit", json!({ "prompt": "Go on" }));
    tokio::time::sleep(Duration::from_secs(7)).await;
    assert!(!asked.is_finished(), "the agent began under a return");
    drop(lock);

    let told = after_the_snapshots(&mut rig).await;
    assert!(matches!(told, CheckpointNews::WentBack(_)), "{told:?}");
    assert_eq!(fs::read_to_string(&cart).unwrap(), "one\n");
    assert!(asked.await.unwrap().0 < 300);
}
