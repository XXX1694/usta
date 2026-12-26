use std::fs;
use std::os::unix::fs::PermissionsExt as _;
use std::path::Path;
use std::process::Command;
use std::sync::Arc;
use std::time::Duration;

use ade_core::{Project, Store, StoreTrouble, TaskSession};
use ade_ui::cockpit::CenterView;
use ade_ui::hearing::{self, Ear, Heard, Hears};
use ade_ui::prefs::{self, Loaded};
use ade_ui::storage::{Keeper, Opening};
use ade_ui::{ids, instance, toasts};
use gpui_kit::test::TestWindowExt;
use gpui_kit::{TestAppContext, VisualTestContext};
use tokio::sync::watch;

use crate::support::settings::click;
use crate::support::stored::{Stand, files, stand, stand_at_a_host, stand_at_a_host_with};
use crate::support::{frame, wait_until};

#[gpui_kit::test]
fn a_damaged_history_is_kept_and_a_new_one_begins_on_a_press(cx: &mut TestAppContext) {
    let (stand, cx) = stand(cx);
    is_damaged(&stand);
    begins_anew_on_a_press(&stand, cx);
}

#[gpui_kit::test]
fn a_damaged_history_of_a_host_is_kept_and_a_new_one_begins_on_a_press(cx: &mut TestAppContext) {
    let (stand, cx) = stand_at_a_host_with(cx, is_damaged);
    begins_anew_on_a_press(&stand, cx);
}

fn damaged() -> String {
    "these are only words, not a database at all. ".repeat(40)
}

fn is_damaged(stand: &Stand) {
    fs::write(stand.file(), damaged()).unwrap();
}

fn begins_anew_on_a_press(stand: &Stand, cx: &mut VisualTestContext) {
    let broken = damaged();
    stand.opens(cx);
    assert_eq!(
        stand.headline(cx).as_deref(),
        Some("Your session history is damaged")
    );
    cx.update(|window, _| {
        assert!(window.find(ids::fault(ids::HISTORY)).visible());
        assert!(window.try_find(ids::SIDEBAR_HOME).is_none());
    });
    assert_eq!(fs::read_to_string(stand.file()).unwrap(), broken);

    click(ids::fault_main(ids::HISTORY), cx);
    stand.waits_for_the_history(cx);

    let names = files(stand.folder.path());
    assert_eq!(names.len(), 2, "{names:?}");
    let aside = names.iter().find(|name| *name != "usta.db").unwrap();
    let kept = fs::read_to_string(stand.folder.path().join(aside)).unwrap();
    assert_eq!(kept, broken, "nothing of the old file is lost");
    let told = cx.update(|_, cx| toasts::shown(cx));
    assert_eq!(told[0].message().as_ref(), aside);
    assert!(
        stand.kept.borrow().is_some(),
        "the new one is saved at quit"
    );
}

#[gpui_kit::test]
fn a_newer_history_leaves_its_projects_in_a_new_one(cx: &mut TestAppContext) {
    let (stand, cx) = stand(cx);
    let shop = Project::new("shop", "/work/shop");
    Store::open(&stand.file())
        .unwrap()
        .upsert_project(&shop)
        .unwrap();
    sqlite(&stand.file(), "PRAGMA user_version = 9999");
    stand.opens(cx);
    assert_eq!(
        stand.headline(cx).as_deref(),
        Some("A newer Usta wrote your session history")
    );

    click(ids::fault_also(ids::HISTORY), cx);
    stand.waits_for_the_history(cx);

    wait_until(cx, "the project to be there", |cx| {
        stand
            .cockpit
            .read_with(cx, |cockpit, _| cockpit.state().project(shop.id).is_some())
    });
}

fn sqlite(file: &Path, asked: &str) {
    let mut sqlite = Command::new("/usr/bin/sqlite3");
    let sqlite = sqlite.args(["-cmd", ".timeout 10000"]);
    let done = sqlite.arg(file).arg(asked).status().unwrap();
    assert!(done.success(), "{asked}");
}

#[gpui_kit::test]
fn a_newer_history_offers_the_copy_and_goes_back_to_it(cx: &mut TestAppContext) {
    let (stand, cx) = stand(cx);
    goes_back_to_the_copy(&stand, cx);
}

#[gpui_kit::test]
fn a_host_goes_back_to_the_copy_as_well(cx: &mut TestAppContext) {
    let (stand, cx) = stand_at_a_host(cx);
    goes_back_to_the_copy(&stand, cx);
}

fn goes_back_to_the_copy(stand: &Stand, cx: &mut VisualTestContext) {
    let store = Store::open(&stand.file()).unwrap();
    let shop = Project::new("shop", "/work/shop");
    let (kept, later) = (
        TaskSession::new("Fix the total", "", "/work/shop").with_project(shop.id),
        TaskSession::new("Begun later", "", "/work/shop").with_project(shop.id),
    );
    store.upsert_project(&shop).unwrap();
    store.upsert_session(&kept).unwrap();
    let copies = stand.folder.path().join("copies");
    fs::create_dir(&copies).unwrap();
    let copy = copies.join("usta-v9-20260924-101500-000.db");
    sqlite(&stand.file(), &format!(".backup '{}'", copy.display()));
    store.upsert_session(&later).unwrap();
    drop(store);
    sqlite(&stand.file(), "PRAGMA user_version = 9999");

    stand.opens(cx);
    let advice = stand.cockpit.read_with(cx, |cockpit, _| {
        cockpit.fault_of_history().unwrap().advice().to_owned()
    });
    assert!(advice.contains("the copy of 24 September"), "{advice}");
    click(ids::fault_also(ids::HISTORY), cx);
    assert!(
        stand.headline(cx).is_some(),
        "nothing happens before the answer"
    );
    click(ids::QUESTION_ANSWER, cx);
    stand.waits_for_the_history(cx);

    let store = Arc::clone(&stand.kept.borrow().as_ref().unwrap().store);
    assert!(store.session(kept.id).unwrap().is_some());
    assert!(store.session(later.id).unwrap().is_none());
    let names = files(stand.folder.path());
    let aside = names.iter().find(|name| *name != "usta.db").unwrap();
    let told = cx.update(|_, cx| toasts::shown(cx));
    assert_eq!(told[0].message().as_ref(), aside);
    let newer = ade_core::projects_left_in(&stand.folder.path().join(aside));
    assert_eq!(newer, [shop], "the newer one is kept whole");
}

#[gpui_kit::test]
fn a_history_that_cannot_be_copied_is_not_updated(cx: &mut TestAppContext) {
    let (stand, cx) = stand(cx);
    drop(Store::open(&stand.file()).unwrap());
    sqlite(
        &stand.file(),
        "DROP TABLE variants; DROP TABLE variant_groups; DROP TABLE plan_steps; \
         DROP TABLE queue_sends; DROP TABLE queue_runs; DROP TABLE queue_tasks; \
         DROP TABLE queue_routines; DROP TABLE queue_state; DROP TABLE plan_seen; \
         DROP TABLE heard_words; DROP TABLE heard_events; DROP INDEX sessions_not_heard; \
         ALTER TABLE sessions DROP COLUMN heard; \
         DROP INDEX trace_events_by_parent; DROP INDEX trace_events_landmarks; \
         ALTER TABLE sessions DROP COLUMN packed_at; ALTER TABLE sessions DROP COLUMN freed; \
         DROP INDEX trace_events_outputs; DROP INDEX trace_events_git; \
         ALTER TABLE trace_events DROP COLUMN runs_git; \
         ALTER TABLE trace_events DROP COLUMN fact; \
         ALTER TABLE sessions DROP COLUMN activity_fact; \
         ALTER TABLE sessions DROP COLUMN attention_fact; \
         ALTER TABLE sessions DROP COLUMN rested_at; ALTER TABLE sessions DROP COLUMN seen_at; \
         DROP TABLE copy_ports; ALTER TABLE sessions DROP COLUMN guest; DROP TABLE forge_prs; DROP TABLE forge_watch; \
         DROP TABLE forge_repairs; DROP TABLE issue_links; \
         ALTER TABLE sessions DROP COLUMN strangers; \
         ALTER TABLE sessions DROP COLUMN phone_wanted; \
         ALTER TABLE sessions DROP COLUMN phone_seen_at; \
         CREATE INDEX trace_events_git ON trace_events (session_id); PRAGMA user_version = 9",
    );
    let copies = stand.folder.path().join("copies");
    fs::write(&copies, "a file where the folder should be").unwrap();
    stand.opens(cx);
    assert_eq!(
        stand.headline(cx).as_deref(),
        Some("Usta could not copy your session history")
    );

    fs::remove_file(&copies).unwrap();
    click(ids::fault_main(ids::HISTORY), cx);
    stand.waits_for_the_history(cx);
    assert_eq!(files(&copies).len(), 1);
}

#[gpui_kit::test]
fn a_copy_that_takes_its_time_is_said_and_a_quick_one_is_not(cx: &mut TestAppContext) {
    let (stand, cx) = stand(cx);
    let (copies, begun) = watch::channel(false);
    let says = |cx: &mut VisualTestContext| {
        cx.update(|window, _| window.try_find(ids::HISTORY_COPIED).is_some())
    };
    let waits = |cx: &mut VisualTestContext, millis: u64| {
        cx.executor().advance_clock(Duration::from_millis(millis));
        cx.run_until_parked();
        frame(cx);
    };
    stand.cockpit.update(cx, |cockpit, cx| {
        cockpit.read_the_store(true, cx);
        cockpit.tell_of_a_copy(begun, cx);
    });
    waits(cx, 5_000);
    assert!(!says(cx), "nothing is copied");
    copies.send_replace(true);
    waits(cx, 900);
    assert!(!says(cx), "most copies are over by now");
    waits(cx, 200);
    assert!(says(cx));
    stand
        .cockpit
        .update(cx, |cockpit, cx| cockpit.read_the_store(false, cx));
    waits(cx, 2_000);
    assert!(!says(cx));
}

#[gpui_kit::test]
fn a_way_back_that_is_closed_leaves_the_newer_history_and_the_offer(cx: &mut TestAppContext) {
    let (stand, cx) = stand(cx);
    drop(Store::open(&stand.file()).unwrap());
    let copies = stand.folder.path().join("copies");
    fs::create_dir(&copies).unwrap();
    let copy = copies.join("usta-v9-20260924-101500-000.db");
    sqlite(&stand.file(), &format!(".backup '{}'", copy.display()));
    sqlite(&stand.file(), "PRAGMA user_version = 9999");
    stand.opens(cx);
    fs::create_dir(stand.folder.path().join("usta.db-new")).unwrap();

    click(ids::fault_also(ids::HISTORY), cx);
    click(ids::QUESTION_ANSWER, cx);
    let said = |cx: &mut VisualTestContext| {
        stand.cockpit.read_with(cx, |cockpit, _| {
            let fault = cockpit.fault_of_history()?;
            Some(fault.details()?.to_owned())
        })
    };
    wait_until(cx, "the reason to be told", |cx| {
        said(cx).is_some_and(|said| said.contains("going back to the copy"))
    });
    assert_eq!(
        stand.headline(cx).as_deref(),
        Some("A newer Usta wrote your session history")
    );
    assert_eq!(files(stand.folder.path()), ["usta.db"]);
}

#[gpui_kit::test]
fn the_folder_usta_makes_for_the_history_is_closed_to_others(cx: &mut TestAppContext) {
    let (stand, _) = stand(cx);
    let file = stand.folder.path().join("own/usta.db");
    let keeper = Keeper::new(stand.runtime.handle(), stand.bus.clone(), file.clone());
    let _claimed = instance::claim(file.parent().unwrap()).unwrap();
    let stored = stand.runtime.block_on(keeper.open());
    let mode = fs::metadata(file.parent().unwrap()).unwrap().permissions();
    assert_eq!(mode.mode() & 0o777, 0o700);
    assert!(stored.is_ok());
}

#[gpui_kit::test]
fn a_press_while_usta_tries_again_is_not_lost(cx: &mut TestAppContext) {
    let (stand, cx) = stand(cx);
    fs::write(stand.file(), "only words. ".repeat(100)).unwrap();
    stand.opens(cx);
    stand.cockpit.update(cx, |cockpit, cx| {
        cockpit.open_history(Opening::Again, cx);
        cockpit.open_history(Opening::Anew, cx);
    });
    stand.waits_for_the_history(cx);
    assert_eq!(files(stand.folder.path()).len(), 2);
}

#[gpui_kit::test]
fn a_kill_in_the_middle_does_not_hide_where_the_old_history_is(cx: &mut TestAppContext) {
    let (stand, cx) = stand(cx);
    let aside = "usta-2026-12-23.db";
    fs::write(stand.folder.path().join(aside), "the old one").unwrap();
    fs::write(stand.folder.path().join("usta.db-kept"), aside).unwrap();
    stand.opens(cx);
    assert_eq!(stand.headline(cx), None);
    let told = cx.update(|_, cx| toasts::shown(cx));
    assert_eq!(told[0].message().as_ref(), aside);
}

#[gpui_kit::test]
fn a_history_that_may_not_be_opened_goes_on_by_itself(cx: &mut TestAppContext) {
    let (stand, cx) = stand(cx);
    goes_on_by_itself(&stand, cx);
}

#[gpui_kit::test]
fn a_host_that_may_not_open_its_history_goes_on_by_itself(cx: &mut TestAppContext) {
    let (stand, cx) = stand_at_a_host(cx);
    goes_on_by_itself(&stand, cx);
}

fn goes_on_by_itself(stand: &Stand, cx: &mut VisualTestContext) {
    fs::create_dir(stand.file()).unwrap();
    stand.opens(cx);
    let trouble = stand
        .cockpit
        .read_with(cx, |cockpit, _| cockpit.fault_of_history().is_some());
    assert!(trouble);
    assert!(StoreTrouble::Closed.may_pass());

    fs::remove_dir(stand.file()).unwrap();
    cx.executor()
        .advance_clock(std::time::Duration::from_secs(6));
    stand.waits_for_the_history(cx);
}

#[gpui_kit::test]
fn a_bridge_that_did_not_start_tries_again_by_itself(cx: &mut TestAppContext) {
    let (stand, cx) = stand(cx);
    let home = stand.folder.path().join("data");
    fs::write(&home, "a file where the folder should be").unwrap();
    let ear = Ear::new(stand.runtime.handle(), stand.bus.clone(), home.clone());
    let heard = Heard::default();
    let bridge = stand.runtime.block_on(ear.listen());
    assert!(bridge.is_err());
    cx.update(|_, cx| hearing::settle(&stand.cockpit, bridge.map(Hears::from), ear, &heard, cx));
    frame(cx);
    let told = |cx: &mut VisualTestContext| {
        stand.cockpit.update(cx, |cockpit, cx| {
            let fault = cockpit.fault_of_the_app(cx)?;
            Some(fault.headline().to_owned())
        })
    };
    assert_eq!(
        told(cx).as_deref(),
        Some("Usta does not hear the agents yet")
    );

    fs::remove_file(&home).unwrap();
    cx.executor()
        .advance_clock(std::time::Duration::from_secs(6));
    wait_until(cx, "the bridge to start", |cx| told(cx).is_none());
    assert!(heard.borrow().0.is_some());
}

#[gpui_kit::test]
fn a_mistake_in_the_settings_is_told_and_its_repair_noticed(cx: &mut TestAppContext) {
    let (stand, cx) = stand(cx);
    let file = stand.folder.path().join("settings.json");
    fs::write(&file, "{\n  oops").unwrap();
    cx.update(|_, cx| prefs::install(Loaded::read(Some(file.clone())), cx));
    let told = |cx: &mut VisualTestContext| {
        stand
            .cockpit
            .update(cx, |cockpit, cx| cockpit.fault_of_the_app(cx).is_some())
    };
    frame(cx);
    assert!(told(cx));
    cx.update(|window, _| assert!(window.find(ids::BAR_FAULT).visible()));

    fs::write(&file, "{\"terminal_font_size\": 15.0}").unwrap();
    cx.executor()
        .advance_clock(std::time::Duration::from_secs(4));
    wait_until(cx, "the repair to be noticed", |cx| !told(cx));
    assert_eq!(
        cx.update(|_, cx| prefs::current(cx)).terminal_font_size,
        15.0
    );
}

#[gpui_kit::test]
fn settings_can_be_reset_and_the_old_file_stays(cx: &mut TestAppContext) {
    let (stand, cx) = stand(cx);
    let file = stand.folder.path().join("settings.json");
    fs::write(&file, "{ oops").unwrap();
    cx.update(|_, cx| prefs::install(Loaded::read(Some(file.clone())), cx));
    stand
        .cockpit
        .update(cx, |cockpit, cx| cockpit.show_settings(cx));
    frame(cx);
    let view = stand.cockpit.read_with(cx, |cockpit, _| cockpit.view());
    assert_eq!(view, CenterView::Settings);
    cx.update(|window, _| {
        assert!(
            window.try_find(ids::BAR_FAULT).is_none(),
            "the page says it already"
        );
    });

    click(ids::fault_also(ids::SETTINGS_FAULT), cx);
    wait_until(cx, "the settings to be new", |cx| {
        cx.update(|_, cx| prefs::fault(cx).is_none())
    });
    assert!(ade_core::Prefs::load(&file).is_ok());
    let old = fs::read_dir(stand.folder.path())
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .find(|path| *path != file && path.extension().is_some_and(|ending| ending == "json"))
        .unwrap();
    assert_eq!(fs::read_to_string(old).unwrap(), "{ oops");
}

#[gpui_kit::test]
fn a_window_beside_a_host_may_look_around_too(cx: &mut TestAppContext) {
    let (stand, cx) = stand_at_a_host(cx);
    stand.opens(cx);
    let can_look = |cx: &mut VisualTestContext| {
        stand.cockpit.read_with(cx, |cockpit, cx| {
            cockpit.connections().read(cx).can_look_around()
        })
    };
    assert!(!can_look(cx));
    let home = stand.folder.path().join("data");
    let ear = Ear::new(stand.runtime.handle(), stand.bus.clone(), home);
    let hears = Hears::AtTheHost(Arc::clone(stand.host.as_ref().unwrap()));
    let heard = Heard::default();
    cx.update(|_, cx| hearing::settle(&stand.cockpit, Ok(hears), ear, &heard, cx));
    frame(cx);
    assert!(can_look(cx), "Check in Settings has whom to ask");
}
