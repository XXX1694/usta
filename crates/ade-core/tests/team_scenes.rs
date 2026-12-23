#![allow(clippy::unwrap_used, clippy::expect_used)]

mod common;

use ade_core::team::Member;
use ade_core::{BusEvent, Party, Picture, Reel, Scene, Standing, Team, Teams, WordKind};
use chrono::{DateTime, Utc};

use common::traces;

fn team(events: &[BusEvent], scene: Scene) -> Team {
    let shown = scene.set().shown.unwrap();
    let own = traces(events).into_iter();
    let own: Vec<_> = own.filter(|event| event.session_id == shown).collect();
    let teams = Teams::from_events(own.iter().map(AsRef::as_ref));
    assert_eq!(teams.all().len(), 1);
    teams.latest().unwrap().clone()
}

fn at_first(scene: Scene) -> Picture {
    team(&scene.set().events, scene).picture(Scene::held_at())
}

fn played(scene: Scene, cues: usize) -> (Team, DateTime<Utc>) {
    let mut staged = scene.set();
    let mut events = std::mem::take(&mut staged.events);
    for _ in 0..cues.min(staged.player.cues_left()) {
        events.extend(staged.player.play().unwrap().events);
    }
    let team = team(&events, scene);
    let at = team.heard().unwrap();
    (team, at)
}

fn standings(picture: &Picture) -> Vec<Standing> {
    picture.members.iter().map(Member::standing).collect()
}

#[test]
fn the_team_is_nameless_and_goes_through_everything_that_can_happen() {
    use Standing::{AsksYou, Done, Failed, Works};
    let picture = at_first(Scene::Team);
    assert_eq!(standings(&picture), [Done, Works, Works, Works]);
    assert!(picture.members.iter().all(|member| member.name().is_none()));
    let shared: Vec<&str> = picture.shared_files().map(|it| it.path.as_str()).collect();
    assert_eq!(shared, ["lib/expenses/expense.dart"]);

    let after = |cues| {
        let (team, at) = played(Scene::Team, cues);
        team.picture(at)
    };
    assert_eq!(standings(&after(2)), [Done, AsksYou, Works, Works]);
    assert_eq!(after(4).members[2].standing(), Failed);
    assert_eq!(after(5).members[2].rounds(), 2);
    let over = after(usize::MAX).at_rest();
    assert!(over.is_over());
    assert_eq!(standings(&over), [Done; 4]);
    assert_eq!(over.members[3].rounds(), 2);
    let tolls = over.members.iter().filter_map(|it| it.toll());
    let tolls: Vec<u64> = tolls.map(|toll| toll.tokens).collect();
    assert_eq!(tolls, [48_200, 61_900, 57_400, 39_800]);
    let to_a_stranger = |party: &Party| matches!(party, Party::Stranger(_));
    assert!(!over.words.iter().any(|word| to_a_stranger(&word.to)));
}

#[test]
fn agents_with_names_write_to_each_other() {
    let picture = at_first(Scene::TeamNamed);
    let names: Vec<_> = picture.members.iter().filter_map(Member::name).collect();
    assert_eq!(names, ["storage", "form", "upload"]);
    let key = |at: usize| picture.members[at].key().unwrap();
    let words: Vec<_> = picture
        .words
        .iter()
        .filter(|word| word.kind == WordKind::Message)
        .map(|word| (word.from.clone(), word.to.clone()))
        .collect();
    let (storage, upload) = (Party::Member(key(0)), Party::Member(key(2)));
    assert_eq!(
        words,
        [(upload.clone(), storage.clone()), (storage, upload)]
    );
}

#[test]
fn a_crowd_is_fifteen_with_three_who_lead_their_own() {
    use Standing::{Failed, Waits, Works};
    let picture = at_first(Scene::TeamCrowd);
    assert_eq!(picture.members.len(), 15);
    let count = |standing| {
        let all = standings(&picture).into_iter();
        all.filter(|it| *it == standing).count()
    };
    assert_eq!((count(Waits), count(Failed), count(Works)), (3, 1, 6));
    let deepest = picture.members.iter().filter_map(Member::key);
    assert_eq!(deepest.map(|key| picture.depth(key)).max(), Some(2));
    assert_eq!(picture.shared_files().count(), 1);
    assert_eq!(at_first(Scene::TeamOne).members.len(), 1);
}

#[test]
fn every_team_can_be_played_again_and_ends_as_it_was() {
    for scene in Scene::ALL.into_iter().filter(|scene| scene.has_a_team()) {
        let (team, at) = played(scene, usize::MAX);
        let reel = Reel::of(&team);
        let last = reel.picture(reel.length()).unwrap();
        assert_eq!(last, team.picture(at), "{}", scene.name());
        assert_eq!(reel.stops().len(), last.words.len());
        assert!(reel.length().as_secs() <= 15, "{}", scene.name());
    }
}

#[test]
fn a_team_that_is_done_leaves_no_question_open() {
    for scene in Scene::ALL.into_iter().filter(|scene| scene.has_a_team()) {
        let mut staged = scene.set();
        let mut events = std::mem::take(&mut staged.events);
        while let Some(played) = staged.player.play() {
            events.extend(played.events);
        }
        let mut last = std::collections::HashMap::new();
        for event in &events {
            if let BusEvent::Trace(trace) = event
                && Some(trace.session_id) == staged.shown
            {
                last.insert(trace.id, trace.awaits_user());
            }
        }
        assert!(last.into_values().all(|awaits| !awaits), "{}", scene.name());
    }
}
