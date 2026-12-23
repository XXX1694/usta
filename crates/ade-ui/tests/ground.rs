#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::fs;
use std::path::Path;

use ade_bridge::Health;
use ade_core::ProjectId;
use ade_project::settings_file;
use ade_ui::cockpit::{CenterView, Choices};
use ade_ui::{Shell, ids, new_session, toasts};
use gpui_kit::test::TestWindowExt;
use gpui_kit::{Entity, TestAppContext, VisualTestContext};

use support::failing::{headline, offers};
use support::settings::click;
use support::stand::{Stand, allow, asked, later, stand};
use support::{frame, use_fake_agent};

#[gpui_kit::test]
fn a_folder_that_comes_back_is_noticed_without_a_restart(cx: &mut TestAppContext) {
    let (stand, _shell, cx) = stand(cx);
    let (here, away) = (stand.folder("shop"), stand.base.join("away"));
    let shop = stand.add(&here, cx);
    fs::rename(&here, &away).unwrap();
    stand
        .cockpit
        .update(cx, |cockpit, cx| cockpit.show_settings(cx));
    stand
        .cockpit
        .update(cx, |cockpit, cx| cockpit.show_home(cx));
    frame(cx);
    assert!(stand.said(shop, cx).is_some(), "Home looks by itself");

    click(ids::home_mend(shop), cx);
    let shown = stand.cockpit.read_with(cx, |cockpit, _| cockpit.view());
    assert_eq!(shown, CenterView::Project(shop), "Home leads to the repair");

    fs::rename(&away, &here).unwrap();
    later(cx);
    assert_eq!(stand.said(shop, cx), None);
}

#[gpui_kit::test]
fn broken_settings_name_the_line_and_their_repair_is_noticed(cx: &mut TestAppContext) {
    let (stand, _shell, cx) = stand(cx);
    let root = stand.folder("shop");
    let file = settings_file(&root);
    fs::create_dir_all(file.parent().unwrap()).unwrap();
    let broken = "{\n  \"model\": \"opus\",\n  \"hooks\": [ oops\n";
    fs::write(&file, broken).unwrap();

    stand.bring(&root, cx);

    let shop = stand.cockpit.read_with(cx, |cockpit, _| {
        let CenterView::Project(shown) = cockpit.view() else {
            panic!("the page of the project says what is wrong");
        };
        shown
    });
    let (headline, advice) = stand.said(shop, cx).unwrap();
    assert_eq!(headline, "This project's Claude settings have a mistake");
    assert!(advice.contains("Line 3"), "{advice}");
    assert!(cx.update(|_, cx| toasts::shown(cx)).is_empty(), "said once");
    assert_eq!(fs::read_to_string(&file).unwrap(), broken);
    click(ids::fault_details(ids::GROUND), cx);
    cx.update(|window, _| assert!(window.find(ids::fault_raw(ids::GROUND)).visible()));

    fs::write(&file, "{ \"model\": \"opus\" }").unwrap();
    later(cx);

    assert_eq!(stand.said(shop, cx), None);
    assert_eq!(stand.health(shop, cx), Some(Health::Installed));
    let kept = fs::read_to_string(&file).unwrap();
    assert!(kept.contains("\"model\": \"opus\""), "{kept}");
}

fn chat_in(stand: &Stand, shell: &Entity<Shell>, shop: ProjectId, cx: &mut VisualTestContext) {
    let agent = stand.folder("agent");
    use_fake_agent(shell, &agent, cx);
    cx.update(|window, cx| {
        stand.cockpit.update(cx, |cockpit, cx| {
            cockpit.start_session(shop, Choices::default(), window, cx)
        })
    })
    .unwrap();
    frame(cx);
}

#[gpui_kit::test]
fn the_chat_names_what_is_wrong_with_the_folder_and_offers_its_repair(cx: &mut TestAppContext) {
    let (stand, shell, cx) = stand(cx);
    let root = stand.folder("shop");
    let file = settings_file(&root);
    fs::create_dir_all(file.parent().unwrap()).unwrap();
    fs::write(&file, "{ oops").unwrap();
    let shop = stand.add(&root, cx);
    chat_in(&stand, &shell, shop, cx);
    assert_eq!(
        headline(cx),
        "This project's Claude settings have a mistake"
    );
    assert_eq!(offers(cx), "Open the file");

    fs::write(&file, "{}").unwrap();
    allow(file.parent().unwrap(), 0o555);
    later(cx);
    assert_eq!(headline(cx), "Usta cannot write in this folder");
    assert_eq!(offers(cx), "Show in Finder");

    allow(file.parent().unwrap(), 0o755);
    later(cx);
    assert_eq!(stand.health(shop, cx), Some(Health::Installed));
}

#[gpui_kit::test]
fn a_read_only_folder_is_told_and_works_once_it_may_be_written(cx: &mut TestAppContext) {
    let (stand, _shell, cx) = stand(cx);
    let root = stand.folder("shop");
    allow(&root, 0o555);
    let shop = stand.add(&root, cx);
    later(cx);
    let (headline, _) = stand.said(shop, cx).unwrap();
    assert_eq!(headline, "Usta cannot write in this folder");
    assert!(cx.update(|_, cx| toasts::shown(cx)).is_empty());

    allow(&root, 0o755);
    later(cx);
    assert_eq!(stand.said(shop, cx), None);
    assert_eq!(stand.health(shop, cx), Some(Health::Installed));
}

#[gpui_kit::test]
fn new_session_looks_at_the_folder_when_it_opens(cx: &mut TestAppContext) {
    let (stand, _shell, cx) = stand(cx);
    let here = stand.folder("shop");
    let shop = stand.add(&here, cx);
    fs::rename(&here, stand.base.join("away")).unwrap();
    cx.update(|window, cx| new_session::open(&stand.cockpit, Some(shop), window, cx));
    frame(cx);
    assert!(stand.said(shop, cx).is_some());
    cx.update(|window, _| {
        assert_eq!(window.find(ids::NEW_SESSION_START).disabled(), Some(true));
    });
}

#[gpui_kit::test]
fn a_folder_that_lets_nobody_in_is_not_added(cx: &mut TestAppContext) {
    let (stand, _shell, cx) = stand(cx);
    let root = stand.folder("secret");
    allow(&root, 0o000);
    stand.bring(&root, cx);
    allow(&root, 0o755);
    assert!(asked(cx), "it says why and what to do");
    let is_empty = stand
        .cockpit
        .read_with(cx, |cockpit, _| cockpit.state().projects().is_empty());
    assert!(is_empty);
}

#[gpui_kit::test]
fn a_folder_inside_a_project_is_added_only_when_it_is_meant(cx: &mut TestAppContext) {
    let (stand, _shell, cx) = stand(cx);
    stand.add(&stand.folder("shop"), cx);
    let inner = stand.folder("shop/api");
    let count = |cx: &mut VisualTestContext| {
        stand
            .cockpit
            .read_with(cx, |cockpit, _| cockpit.state().projects().len())
    };

    stand.bring(&inner, cx);
    assert!(asked(cx));
    click(ids::QUESTION_CANCEL, cx);
    assert_eq!(count(cx), 1);

    stand.bring(&inner, cx);
    click(ids::QUESTION_ANSWER, cx);
    assert_eq!(count(cx), 2);
    stand.bring(&inner, cx);
    assert_eq!(count(cx), 2, "the same folder is one project");
}

#[gpui_kit::test]
fn the_whole_mac_is_not_a_project(cx: &mut TestAppContext) {
    let (stand, _shell, cx) = stand(cx);
    stand.bring(Path::new("/"), cx);
    assert!(asked(cx));
    let is_empty = stand
        .cockpit
        .read_with(cx, |cockpit, _| cockpit.state().projects().is_empty());
    assert!(is_empty);
}

#[gpui_kit::test]
fn usta_leaves_every_project_on_one_press_and_takes_nothing_else_along(cx: &mut TestAppContext) {
    let (stand, _shell, cx) = stand(cx);
    let (shop, blog) = (stand.folder("shop"), stand.folder("blog"));
    let file = settings_file(&shop);
    fs::create_dir_all(file.parent().unwrap()).unwrap();
    fs::write(&file, "{ \"model\": \"opus\" }").unwrap();
    let ids_of = [stand.add(&shop, cx), stand.add(&blog, cx)];
    assert!(fs::read_to_string(&file).unwrap().contains("usta-hook"));
    stand
        .cockpit
        .update(cx, |cockpit, cx| cockpit.show_settings(cx));
    frame(cx);

    click(ids::SETTINGS_LEAVE, cx);
    click(ids::QUESTION_ANSWER, cx);

    for id in ids_of {
        assert_eq!(stand.health(id, cx), Some(Health::Missing));
    }
    let left = fs::read_to_string(&file).unwrap();
    assert!(
        left.contains("opus") && !left.contains("usta-hook"),
        "{left}"
    );
    assert!(!settings_file(&blog).exists());
    later(cx);
    assert_eq!(
        stand.health(ids_of[0], cx),
        Some(Health::Missing),
        "nobody puts them back"
    );
    cx.update(|window, _| {
        assert_eq!(window.find(ids::SETTINGS_LEAVE).disabled(), Some(true));
    });
}

#[gpui_kit::test]
fn a_status_line_of_the_person_is_named_on_the_page(cx: &mut TestAppContext) {
    let (stand, _shell, cx) = stand(cx);
    let root = stand.folder("shop");
    let file = settings_file(&root);
    fs::create_dir_all(file.parent().unwrap()).unwrap();
    fs::write(
        &file,
        r#"{"statusLine":{"type":"command","command":"my-line"}}"#,
    )
    .unwrap();
    let (shop, blog) = (stand.add(&root, cx), stand.folder("blog"));
    let blog = stand.add(&blog, cx);
    for (project, told) in [(shop, true), (blog, false)] {
        stand.show(project, cx);
        cx.update(|window, _| {
            assert_eq!(window.try_find(ids::PROJECT_OWN_LINE).is_some(), told);
        });
    }
    assert!(fs::read_to_string(&file).unwrap().contains("my-line"));
}
