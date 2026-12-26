use ade_acp::{Lacks, Over};
use ade_core::{BusEvent, TraceKind};

use crate::support::{Rig, over};

#[tokio::test]
async fn a_turn_goes_through_noise_and_nothing_foreign_comes_into_the_chat() {
    let mut rig = Rig::stands().await;
    let talk = rig.talks("noise");
    talk.says("Go on");
    rig.session_that("the end", |session| {
        session.activity.as_deref() == Some("Done, in spite of everything.")
            && !session.main_agent_works()
    })
    .await;
    let mut told = rig.told();
    told.retain(|(kind, _)| *kind != TraceKind::Permission);
    let kinds: Vec<TraceKind> = told.iter().map(|(kind, _)| *kind).collect();
    let wanted = [TraceKind::Prompt, TraceKind::Command, TraceKind::Message];
    assert_eq!(kinds, wanted, "{told:?}");
    assert_eq!(told[1].1, "make");
    let is_long = |event: &BusEvent| match event {
        BusEvent::Trace(row) => serde_json::to_string(row).unwrap().len() > 64 * 1024,
        _ => false,
    };
    assert!(!rig.seen.iter().any(is_long));
}

#[tokio::test]
async fn who_only_babbles_does_not_speak_the_protocol() {
    let rig = Rig::stands().await;
    let talk = rig.talks("babbles");
    talk.says("Go on");
    assert_eq!(over(&talk).await, Over::Lacks(Lacks::Acp));
}
