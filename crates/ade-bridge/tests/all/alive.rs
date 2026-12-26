use serde_json::{Value, json};

use crate::install::{installer, settings};
use crate::support::rig;

#[tokio::test(flavor = "multi_thread")]
async fn a_status_line_alone_does_not_say_that_the_hooks_live() {
    let mut rig = rig().await;
    let line = json!({ "session_id": "s", "rate_limits": {
        "five_hour": { "used_percentage": 41 }
    } });
    assert_eq!(rig.send("/status/", &line.to_string()).await.0, 200);
    rig.quiet().await;
    let session = rig.latest_session();
    assert!(session.plan.is_some(), "its figures are read all the same");
    assert_eq!(session.heard_at, None, "nobody guards this agent");

    let session = rig
        .told("SessionStart", json!({ "source": "startup" }))
        .await;
    assert!(session.heard_at.is_some());
}

#[test]
fn a_session_is_given_the_hooks_of_the_file_word_for_word() {
    let (home, project) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    let installer = installer(home.path());
    installer.install(project.path()).unwrap();

    let given: Value = serde_json::from_str(&installer.for_one_session()).unwrap();

    assert!(given["hooks"].is_object(), "{given}");
    assert_eq!(given["hooks"], settings(project.path())["hooks"]);
}
