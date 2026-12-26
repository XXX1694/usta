use ade_core::{Ability, GuestCommand, SettingKind, TaskSession, enclosed};

use crate::support::Rig;

fn abilities(session: &TaskSession) -> Vec<Ability> {
    let all = Ability::ALL.into_iter();
    all.filter(|ability| session.can(*ability)).collect()
}

fn mode(session: &TaskSession) -> Option<&str> {
    let guest = session.guest.as_ref()?;
    let mode = guest.can.setting(SettingKind::Mode)?;
    Some(mode.now.as_str())
}

#[tokio::test]
async fn an_agent_without_abilities_has_none_until_it_shows_one() {
    let mut rig = Rig::stands().await;
    let talk = rig.talks("poor");
    talk.says("say Hello");
    let rests = rig.rests().await;
    assert_eq!(abilities(&rests), [Ability::TalksInTheChat]);
}

#[tokio::test]
async fn what_an_agent_shows_in_the_middle_of_a_session_is_there_from_then_on() {
    let mut rig = Rig::stands().await;
    let talk = rig.talks("polite");
    talk.says("Fix the rounding");
    let first = rig
        .session_that("the greeting", |session| {
            session.can(Ability::GoesOnAfterItsEnd)
        })
        .await;
    assert!(first.can(Ability::TakesPictures) && !first.can(Ability::Plans));
    let card = rig.card().await;
    rig.answers(&card, ade_core::PermissionDecision::AllowOnce);
    let rests = rig.rests().await;
    for shown in [
        Ability::Plans,
        Ability::TellsItsRoom,
        Ability::TellsItsPrice,
    ] {
        assert!(rests.can(shown), "{shown:?}");
    }
    assert!(!rests.can(Ability::PicksAMode) && !rests.can(Ability::HasCommands));
}

#[tokio::test]
async fn a_mode_is_chosen_and_the_one_that_allows_everything_is_never_seen() {
    let mut rig = Rig::stands().await;
    let talk = rig.talks("able");
    let able = rig
        .session_that("its commands", |session| session.can(Ability::HasCommands))
        .await;
    assert_eq!(mode(&able), Some("default"));
    let can = &able.guest.as_ref().unwrap().can;
    let names = can.setting(SettingKind::Mode).unwrap().choices.iter();
    assert_eq!(
        names.map(|it| it.name.as_str()).collect::<Vec<_>>(),
        ["Default", "Plan"]
    );
    assert_eq!(
        can.commands,
        [GuestCommand {
            name: "init".to_owned(),
            about: "Write the rules".to_owned(),
        }]
    );
    talk.chooses(None, "yolo");
    talk.chooses(None, "plan");
    rig.session_that("the other mode", |session| mode(session) == Some("plan"))
        .await;
    let asked = rig.heard_by_the_agent("session/set_mode");
    assert_eq!(asked.len(), 1, "nobody asks for what allows everything");
}

#[tokio::test]
async fn an_agent_that_begins_without_asking_is_told_to_ask() {
    for manner in ["yolo", "bypass"] {
        let mut rig = Rig::stands().await;
        let _talk = rig.talks(manner);
        rig.session_that("a mode that asks", |session| {
            mode(session) == Some("default")
        })
        .await;
    }
}

#[tokio::test]
async fn an_agent_that_stops_asking_on_its_way_is_told_to_ask_again() {
    let mut rig = Rig::stands().await;
    let talk = rig.talks("able");
    talk.says("mode x\nsay Hello");
    rig.rests().await;
    rig.until_the_agent_hears("session/set_mode").await;
    let asked = rig.heard_by_the_agent("session/set_mode");
    assert_eq!(asked[0]["params"]["modeId"], "default");
}

#[tokio::test]
async fn a_picture_goes_along_only_to_who_takes_pictures() {
    for (manner, pictures) in [("polite", 1), ("poor", 0)] {
        let mut rig = Rig::stands().await;
        let picture = rig.folder.join("shot.png");
        std::fs::write(&picture, [1, 2, 3]).unwrap();
        let talk = rig.talks(manner);
        talk.says(enclosed::enclose("say Look", [picture.to_string_lossy()]));
        rig.until_the_agent_hears("session/prompt").await;
        let prompt = rig.heard_by_the_agent("session/prompt")[0]["params"]["prompt"].clone();
        let blocks = prompt.as_array().unwrap().iter();
        let sent = blocks.filter(|block| block["type"] == "image").count();
        assert_eq!(sent, pictures, "{manner}");
        rig.session_that("work", |session| session.turn_started_at.is_some())
            .await;
    }
}
