#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use ade_core::{AgentStatus, BusEvent, EventBus, Project, Store, StoreTrouble};
use ade_ui::cockpit::{CenterView, Cockpit};
use ade_ui::hearing::{self, Ear, Heard};
use ade_ui::history::{Kept, settle};
use ade_ui::prefs::{self, Loaded};
use ade_ui::storage::{Keeper, Opening};
use ade_ui::{ids, toasts};
use gpui_kit::test::TestWindowExt;
use gpui_kit::{Entity, TestAppContext, VisualTestContext};
use tempfile::TempDir;
use tokio::runtime::Runtime;

use support::settings::click;
use support::{cockpit, frame, open_on, wait_until};

struct Stand {
    runtime: Runtime,
    folder: TempDir,
    bus: EventBus,
    kept: Kept,
    cockpit: Entity<Cockpit>,
}

impl Stand {
    fn file(&self) -> PathBuf {
        self.folder.path().join("usta.db")
    }

    fn opens(&self, cx: &mut VisualTestContext) {
        let keeper = Keeper::new(self.runtime.handle(), self.bus.clone(), self.file());
        let opened = self.runtime.block_on(keeper.open());
        cx.update(|window, cx| settle(&self.cockpit, opened, keeper, &self.kept, window, cx));
        frame(cx);
    }

    fn headline(&self, cx: &mut VisualTestContext) -> Option<String> {
        self.cockpit.read_with(cx, |cockpit, _| {
            let fault = cockpit.fault_of_history()?;
            Some(fault.headline().to_owned())
        })
    }

    fn waits_for_the_history(&self, cx: &mut VisualTestContext) {
        wait_until(cx, "the history to open", |cx| self.headline(cx).is_none());
        frame(cx);
    }
}

fn stand(cx: &mut TestAppContext) -> (Stand, &mut VisualTestContext) {
    let bus = EventBus::new(64);
    let (shell, cx) = open_on(cx, &bus);
    cx.executor().allow_parking();
    let stand = Stand {
        runtime: Runtime::new().unwrap(),
        folder: TempDir::new().unwrap(),
        bus,
        kept: Kept::default(),
        cockpit: cockpit(&shell, cx),
    };
    (stand, cx)
}

fn files(folder: &Path) -> Vec<String> {
    let mut names: Vec<String> = fs::read_dir(folder)
        .unwrap()
        .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
        .filter(|name| name.ends_with(".db"))
        .collect();
    names.sort_unstable();
    names
}

fn hurt(file: &Path) {
    let damage = "PRAGMA writable_schema=ON; \
                  UPDATE sqlite_master SET rootpage=99999 WHERE name='trace_events'; \
                  PRAGMA schema_version=4242;";
    let hurt = std::process::Command::new("/usr/bin/sqlite3")
        .arg("-unsafe-testing")
        .arg(file)
        .arg(damage)
        .status()
        .unwrap();
    assert!(hurt.success());
}

#[gpui_kit::test]
fn damage_met_while_reading_is_told_once_in_plain_words(cx: &mut TestAppContext) {
    let (stand, cx) = stand(cx);
    stand.opens(cx);
    let shop = Project::new("shop", "/work/shop");
    let done = support::session(&shop, "Old one", AgentStatus::Done);
    let events = [
        BusEvent::Project(Arc::new(shop)),
        BusEvent::Session(Arc::new(done.clone())),
    ];
    Store::open(&stand.file()).unwrap().record(&events).unwrap();
    for event in events {
        stand.bus.publish(event);
    }
    wait_until(cx, "the session to be known", |cx| {
        stand
            .cockpit
            .read_with(cx, |cockpit, _| cockpit.state().session(done.id).is_some())
    });
    hurt(&stand.file());

    stand
        .cockpit
        .update(cx, |cockpit, cx| cockpit.archive_session(done.id, true, cx));

    let told = |cx: &mut VisualTestContext| {
        stand.cockpit.update(cx, |cockpit, cx| {
            let fault = cockpit.fault_of_the_app(cx)?;
            Some(fault.headline().to_owned())
        })
    };
    wait_until(cx, "the damage to be told", |cx| told(cx).is_some());
    assert_eq!(
        told(cx).as_deref(),
        Some("Your session history was damaged")
    );
    let toasts = cx.update(|_, cx| toasts::shown(cx));
    assert!(toasts.is_empty(), "said twice");
}

#[gpui_kit::test]
fn a_damaged_history_is_kept_and_a_new_one_begins_on_a_press(cx: &mut TestAppContext) {
    let (stand, cx) = stand(cx);
    let broken = "these are only words, not a database at all. ".repeat(40);
    fs::write(stand.file(), &broken).unwrap();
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
    let newer = std::process::Command::new("/usr/bin/sqlite3")
        .arg(stand.file())
        .arg("PRAGMA user_version = 9999")
        .status()
        .unwrap();
    assert!(newer.success());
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
fn a_history_damaged_at_work_has_a_way_out_and_keeps_what_is_open(cx: &mut TestAppContext) {
    let (stand, cx) = stand(cx);
    stand.opens(cx);
    let shop = Project::new("shop", "/work/shop");
    let session = support::session(&shop, "Fix the total", AgentStatus::Idle);
    stand.bus.publish(BusEvent::Project(Arc::new(shop.clone())));
    stand
        .bus
        .publish(BusEvent::Session(Arc::new(session.clone())));
    let known = |cx: &mut VisualTestContext| {
        stand.cockpit.read_with(cx, |cockpit, _| {
            cockpit.state().session(session.id).is_some()
        })
    };
    wait_until(cx, "the session to be known", |cx| known(cx));
    let stored = || Store::open(&stand.file()).unwrap().session(session.id);
    wait_until(cx, "the session to be stored", |_| {
        stored().unwrap().is_some()
    });
    hurt(&stand.file());
    let mut renamed = session.clone();
    renamed.rename("Fix the sum");
    stand.bus.publish(BusEvent::Session(Arc::new(renamed)));
    let told = |cx: &mut VisualTestContext| {
        stand.cockpit.update(cx, |cockpit, cx| {
            let fault = cockpit.fault_of_the_app(cx)?;
            Some((fault.headline().to_owned(), fault.answer()))
        })
    };
    wait_until(cx, "the damage to be told", |cx| {
        cx.executor()
            .advance_clock(std::time::Duration::from_secs(4));
        told(cx).is_some()
    });
    assert_eq!(
        told(cx),
        Some((
            "Your session history was damaged".to_owned(),
            Some("Start a new history")
        ))
    );
    frame(cx);

    click(ids::fault_main(ids::STRIP), cx);

    wait_until(cx, "the damage to be over", |cx| {
        cx.executor()
            .advance_clock(std::time::Duration::from_secs(6));
        told(cx).is_none()
    });
    assert!(known(cx), "nothing on screen went away");
    let told_beside = cx.update(|_, cx| toasts::shown(cx));
    for toast in &told_beside {
        assert!(!toast.message().contains("sqlite"), "{}", toast.message());
    }
    wait_until(cx, "the change to be stored", |_| {
        let kept = stored().unwrap();
        kept.is_some_and(|kept| kept.title == "Fix the sum")
    });
    assert_eq!(files(stand.folder.path()).len(), 2);
}

#[gpui_kit::test]
fn a_history_that_may_not_be_opened_goes_on_by_itself(cx: &mut TestAppContext) {
    let (stand, cx) = stand(cx);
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
    cx.update(|_, cx| hearing::settle(&stand.cockpit, bridge, ear, &heard, cx));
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
    cx.update(|window, _| assert!(window.find(ids::fault(ids::STRIP)).visible()));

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
            window.try_find(ids::fault(ids::STRIP)).is_none(),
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
