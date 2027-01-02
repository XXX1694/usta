use std::fs;
use std::os::unix::fs::symlink;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use ade_bridge::{Forwarder, Health, Installer};
use ade_core::{BusEvent, EventBus, PermissionMode, Project};
use ade_project::settings_file;
use ade_ui::cockpit::Choices;
use ade_ui::{ids, toasts};
use gpui_kit::TestAppContext;
use gpui_kit::test::{TestQueryExt, TestWindowExt};

use crate::support::stand::{allow, asked, later, stand};
use crate::support::{cockpit, feed, frame, open_on, use_fake_agent, wait_until};

const THEIRS: &str = "{ \"model\": \"opus\" }";

fn linked(root: &Path) -> (PathBuf, PathBuf) {
    let (kept, link) = (root.join("conf/local.json"), settings_file(root));
    for file in [&kept, &link] {
        fs::create_dir_all(file.parent().unwrap()).unwrap();
    }
    fs::write(&kept, THEIRS).unwrap();
    symlink("../conf/local.json", &link).unwrap();
    (kept, link)
}

#[gpui_kit::test]
fn settings_that_are_a_link_are_named_in_plain_words_and_left_alone(cx: &mut TestAppContext) {
    let (stand, _shell, cx) = stand(cx);
    let root = stand.folder("shop");
    let (kept, link) = linked(&root);

    stand.bring(&root, cx);

    assert!(!asked(cx), "it is no reason to stop a person");
    let shop = stand.cockpit.read_with(cx, |cockpit, _| {
        let known = cockpit.state().projects();
        known.first().map(|project| project.id)
    });
    let shop = shop.expect("the project is added");
    let said: Vec<String> = cx.update(|_, cx| {
        let shown = toasts::shown(cx);
        shown
            .iter()
            .map(|toast| toast.message().to_string())
            .collect()
    });
    assert_eq!(said, [""; 0], "no words of the journal reach the person");
    assert_eq!(
        stand.said(shop, cx),
        Some((
            "Claude settings here are a link".to_owned(),
            "Usta leaves it alone. Its agents are heard, a claude typed in a terminal here is not."
                .to_owned()
        ))
    );
    assert_eq!(stand.health(shop, cx), Some(Health::Missing));
    assert!(
        fs::symlink_metadata(&link)
            .unwrap()
            .file_type()
            .is_symlink()
    );
    assert_eq!(fs::read_to_string(&kept).unwrap(), THEIRS);
}

#[gpui_kit::test]
fn a_session_beside_linked_settings_starts_and_offers_no_install(cx: &mut TestAppContext) {
    let home = tempfile::tempdir().unwrap();
    let folder = tempfile::tempdir().unwrap();
    let (_kept, link) = linked(folder.path());
    let bus = EventBus::new(256);
    let (shell, cx) = open_on(cx, &bus);
    use_fake_agent(&shell, folder.path(), cx);
    let cockpit = cockpit(&shell, cx);
    let known = Project::new("harbor_app", folder.path());
    feed(&shell, cx, vec![BusEvent::Project(Arc::new(known.clone()))]);
    cockpit.update(cx, |cockpit, cx| {
        cockpit.use_hooks(Installer::new(Forwarder::at(home.path())), cx)
    });
    wait_until(cx, "the look at the hooks", |cx| {
        cockpit.read_with(cx, |cockpit, _| cockpit.hook_health(known.id).is_some())
    });

    let started = cx.update(|window, cx| {
        cockpit.update(cx, |cockpit, cx| {
            let choices = Choices::default().with_mode(PermissionMode::Default);
            cockpit.start_session(known.id, choices, window, cx)
        })
    });
    assert!(started.is_some());
    wait_until(cx, "the session to stand in the window", |cx| {
        cx.update(|window, _| window.try_find(ids::SESSION_STARTING).is_some())
    });
    frame(cx);

    cx.update(|window, _| {
        assert!(window.try_find(ids::SESSION_INSTALL_HOOKS).is_none());
        assert!(window.find(ids::SESSION_STARTING).visible());
    });
    let health = cockpit.read_with(cx, |cockpit, _| cockpit.hook_health(known.id));
    assert_eq!(health, Some(Health::Missing));
    assert!(
        fs::symlink_metadata(&link)
            .unwrap()
            .file_type()
            .is_symlink()
    );
}

#[gpui_kit::test]
fn linked_settings_wait_for_nobody_and_offer_no_install_in_the_menu(cx: &mut TestAppContext) {
    let (stand, _shell, cx) = stand(cx);
    let (shop, docs) = (stand.folder("shop"), stand.folder("docs"));
    linked(&shop);
    let mistaken = settings_file(&docs);
    fs::create_dir_all(mistaken.parent().unwrap()).unwrap();
    fs::write(&mistaken, "{ \"hooks\": [ oops").unwrap();
    stand.bring(&shop, cx);
    let docs = stand.add(&docs, cx);
    let shop = stand.cockpit.read_with(cx, |cockpit, _| {
        let known = cockpit.state().projects();
        known.first().map(|project| project.id).unwrap()
    });
    stand
        .cockpit
        .update(cx, |cockpit, cx| cockpit.show_home(cx));
    crate::support::stand::later(cx);

    cx.update(|window, _| {
        assert!(window.try_find(ids::home_mend(docs)).is_some());
        assert!(window.try_find(ids::home_mend(shop)).is_none());
    });

    crate::support::kept::projects(cx);
    cx.update(|window, cx| window.hover(ids::sidebar_project(shop), cx));
    frame(cx);
    cx.update(|window, cx| window.click(ids::project_menu(shop), cx));
    frame(cx);
    cx.update(|window, _| {
        assert!(window.try_find_by_label("Project settings").is_some());
        let linked = window.try_find_by_label("Claude settings: a symbolic link");
        let linked = linked.expect("the menu says why it offers no install");
        assert_eq!(linked.disabled(), Some(true));
        assert!(
            window
                .try_find_by_label("Write Usta into Claude's settings")
                .is_none()
        );
    });
}

#[gpui_kit::test]
fn a_link_is_no_trouble_while_usta_is_heard_and_a_mistake_behind_it_is_named(
    cx: &mut TestAppContext,
) {
    let (stand, _shell, cx) = stand(cx);
    let (shop, wiki, docs) = (
        stand.folder("shop"),
        stand.folder("wiki"),
        stand.folder("docs"),
    );
    let of_usta = Installer::new(Forwarder::at(&stand.base.join("usta-data")));
    of_usta.install(&docs).unwrap();
    let (kept, _) = linked(&shop);
    fs::copy(settings_file(&docs), &kept).unwrap();
    let (kept, _) = linked(&wiki);
    fs::write(&kept, "{\n \"hooks\": [ oops").unwrap();

    let (shop, wiki) = (stand.add(&shop, cx), stand.add(&wiki, cx));
    later(cx);
    assert_eq!(stand.health(shop, cx), Some(Health::Installed));
    assert_eq!(stand.said(shop, cx), None);
    let (said, _) = stand.said(wiki, cx).expect("the mistake is told");
    assert_eq!(said, "This project's Claude settings have a mistake");
}

#[gpui_kit::test]
fn a_link_the_person_replaced_by_a_file_is_told_no_more(cx: &mut TestAppContext) {
    let (stand, _shell, cx) = stand(cx);
    let root = stand.folder("shop");
    let (_kept, link) = linked(&root);
    let shop = stand.add(&root, cx);
    later(cx);
    assert!(stand.said(shop, cx).is_some());

    fs::remove_file(&link).unwrap();
    fs::write(&link, THEIRS).unwrap();
    for _ in 0..5 {
        later(cx);
    }
    assert_eq!(stand.said(shop, cx), None);
}

#[gpui_kit::test]
fn settings_that_may_only_be_read_are_named_and_left_alone(cx: &mut TestAppContext) {
    let (stand, _shell, cx) = stand(cx);
    let root = stand.folder("shop");
    let file = settings_file(&root);
    fs::create_dir_all(file.parent().unwrap()).unwrap();
    fs::write(&file, THEIRS).unwrap();
    allow(&file, 0o444);
    let shop = stand.add(&root, cx);
    later(cx);

    let said = cx.update(|_, cx| toasts::shown(cx).len());
    assert_eq!(said, 0, "it is no reason to stop a person");
    let (told, _) = stand
        .said(shop, cx)
        .expect("the page of the project says why");
    assert_eq!(told, "Claude settings here may only be read");
    assert_eq!(stand.health(shop, cx), Some(Health::Missing));
    assert_eq!(fs::read_to_string(&file).unwrap(), THEIRS);

    allow(&file, 0o644);
    for _ in 0..5 {
        later(cx);
    }
    assert_eq!(stand.said(shop, cx), None, "it is looked at again");
}
