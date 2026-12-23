#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::cell::Cell;
use std::fs;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::Arc;

use ade_bridge::Health;
use ade_core::{AgentStatus, BusEvent, Project, ProjectId, Store};
use ade_ui::cockpit::Look;
use ade_ui::{ids, projects};
use gpui_kit::test::TestWindowExt;
use gpui_kit::{TestAppContext, VisualTestContext};

use support::settings::click;
use support::stand::{Stand, asked, later, stand};
use support::{feed, frame, session};

fn tries(stand: &Stand, project: ProjectId, root: &Path, cx: &mut VisualTestContext) {
    cx.update(|window, cx| {
        projects::move_to(&stand.cockpit, project, root.to_owned(), window, cx).detach();
    });
    frame(cx);
}

fn place(stand: &Stand, project: ProjectId, cx: &mut VisualTestContext) -> PathBuf {
    stand.cockpit.read_with(cx, |cockpit, _| {
        cockpit.state().project(project).unwrap().root.clone()
    })
}

#[gpui_kit::test]
fn a_moved_folder_is_told_and_found_again_with_its_sessions(cx: &mut TestAppContext) {
    let (stand, shell, cx) = stand(cx);
    let here = stand.folder("shop");
    let store = Arc::new(Store::open_in_memory().unwrap());
    let shop = stand.add(&here, cx);
    let known = stand.cockpit.read_with(cx, |cockpit, _| {
        Project::clone(cockpit.state().project(shop).unwrap())
    });
    store.upsert_project(&known).unwrap();
    let shown = session(&known, "Cart", AgentStatus::Done);
    let shelved = session(&known, "Old one", AgentStatus::Done);
    store.upsert_session(&shelved).unwrap();
    stand
        .cockpit
        .update(cx, |cockpit, cx| cockpit.use_store(Arc::clone(&store), cx));
    feed(&shell, cx, vec![BusEvent::Session(Arc::new(shown.clone()))]);
    assert_eq!(stand.said(shop, cx), None);

    let there = stand.base.join("магазин");
    fs::rename(&here, &there).unwrap();
    stand.show(shop, cx);
    let (headline, _) = stand.said(shop, cx).unwrap();
    assert_eq!(headline, "The project folder is not there");
    cx.update(|window, _| {
        assert!(window.find(ids::fault(ids::GROUND)).visible());
        assert!(
            window.try_find(ids::PROJECT_TABS).is_none(),
            "nothing to set up"
        );
        assert!(window.find(ids::fault_also(ids::GROUND)).visible());
    });

    click(ids::fault_main(ids::GROUND), cx);
    let chosen = there.clone();
    cx.simulate_path_prompt_response(move |_| Some(vec![chosen]));
    frame(cx);

    assert_eq!(stand.said(shop, cx), None);
    stand.cockpit.read_with(cx, |cockpit, _| {
        let project = cockpit.state().project(shop).unwrap();
        assert_eq!(
            (project.root.as_path(), project.name.as_str()),
            (there.as_path(), "магазин")
        );
        assert_eq!(
            cockpit.state().session(shown.id).unwrap().project_root,
            there
        );
    });
    assert_eq!(
        store.session(shelved.id).unwrap().unwrap().project_root,
        there
    );
    assert_eq!(stand.health(shop, cx), Some(Health::Installed));
}

#[gpui_kit::test]
fn a_folder_that_proves_nothing_is_asked_about_and_can_be_changed_again(cx: &mut TestAppContext) {
    let (stand, _shell, cx) = stand(cx);
    let (here, there) = (stand.folder("shop"), stand.base.join("moved"));
    let cart = stand.folder("cart");
    let shop = stand.add(&here, cx);
    fs::rename(&here, &there).unwrap();
    stand.show(shop, cx);

    tries(&stand, shop, &cart, cx);
    assert!(asked(cx), "nothing in it says that it is the shop");
    click(ids::QUESTION_CANCEL, cx);
    assert_eq!(place(&stand, shop, cx), here);
    assert!(!cart.join(".claude").exists(), "nothing was written there");

    tries(&stand, shop, &cart, cx);
    click(ids::QUESTION_ANSWER, cx);
    assert_eq!(place(&stand, shop, cx), cart);

    tries(&stand, shop, &there, cx);
    assert!(!asked(cx), "the hooks of Usta in it prove it");
    assert_eq!(place(&stand, shop, cx), there);
}

#[gpui_kit::test]
fn a_project_does_not_move_into_everything(cx: &mut TestAppContext) {
    let (stand, _shell, cx) = stand(cx);
    let (here, blog) = (stand.folder("shop"), stand.folder("blog"));
    let shop = stand.add(&here, cx);
    stand.add(&blog, cx);
    fs::rename(&here, stand.base.join("away")).unwrap();
    stand.show(shop, cx);

    tries(&stand, shop, Path::new("/"), cx);
    assert!(asked(cx));
    cx.update(|window, _| {
        assert!(
            window.try_find(ids::QUESTION_OTHER).is_none(),
            "there is no way to mean it"
        );
    });
    click(ids::QUESTION_CANCEL, cx);

    tries(&stand, shop, &stand.folder("blog/api"), cx);
    assert!(asked(cx), "a part of another project");
    click(ids::QUESTION_CANCEL, cx);
    assert_eq!(place(&stand, shop, cx), here);
}

#[gpui_kit::test]
fn a_disk_that_does_not_answer_holds_up_nobody_else(cx: &mut TestAppContext) {
    let (stand, _shell, cx) = stand(cx);
    let (dead, shop) = (stand.folder("dead"), stand.folder("shop"));
    let ids_of = [stand.add(&dead, cx), stand.add(&shop, cx)];
    let (tells, told) = tokio::sync::watch::channel(false);
    let asked = Rc::new(Cell::new(0));
    let look: Look = {
        let (hangs, asked) = (dead.clone(), Rc::clone(&asked));
        Rc::new(move |root| {
            if root != hangs {
                return Box::pin(async move { ade_project::look(&root) });
            }
            asked.set(asked.get() + 1);
            let mut told = told.clone();
            Box::pin(async move {
                let _ = told.wait_for(|answers| *answers).await;
                None
            })
        })
    };
    let away = stand.base.join("away");
    fs::rename(&shop, &away).unwrap();
    stand.cockpit.update(cx, |cockpit, cx| {
        cockpit.look_with(look);
        cockpit.look_at_the_ground(cx);
    });
    frame(cx);
    let headline = |project: ProjectId, cx: &mut VisualTestContext| {
        stand.said(project, cx).map(|(headline, _)| headline)
    };
    assert_eq!(
        headline(ids_of[1], cx).as_deref(),
        Some("The project folder is not there"),
        "known at once, although the other one is silent"
    );
    assert_eq!(headline(ids_of[0], cx), None);

    later(cx);
    later(cx);
    later(cx);
    assert_eq!(
        headline(ids_of[0], cx).as_deref(),
        Some("This folder does not answer")
    );
    assert_eq!(asked.get(), 1, "nobody is sent after the first one");
    fs::rename(&away, &shop).unwrap();
    later(cx);
    assert_eq!(headline(ids_of[1], cx), None);

    tells.send(true).unwrap();
    later(cx);
    assert_eq!(headline(ids_of[0], cx), None);
}
