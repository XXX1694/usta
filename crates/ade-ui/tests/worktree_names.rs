#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use ade_core::{AgentKind, Project, ProjectId};
use ade_ui::cockpit::Cockpit;
use ade_ui::ids;
use ade_ui::new_session::{NewSessionForm, Place};
use gpui_kit::component::WindowExt;
use gpui_kit::prelude::*;
use gpui_kit::{Context, Entity, TestAppContext, VisualTestContext, Window};

use support::repo::Repo;
use support::settings::click;
use support::yard::{Desk, branch_of, desk};
use support::{frame, open, wait_until};

fn name(cockpit: &Entity<Cockpit>, desk: &Desk, cx: &mut VisualTestContext) -> Option<String> {
    cockpit.read_with(cx, |cockpit, _| {
        cockpit.worktrees(desk.project)?.free_branch.clone()
    })
}

fn asks_for_a_worktree(desk: &Desk, cx: &mut VisualTestContext) -> String {
    let form = cx.update(|window, cx| {
        let cockpit = desk.cockpit.clone();
        let form = cx.new(|cx| NewSessionForm::new(cockpit, Some(desk.project), window, cx));
        let shown = form.clone();
        window.open_dialog(cx, move |dialog, _, _| dialog.child(shown.clone()));
        form
    });
    wait_until(cx, "a name to be offered", |cx| {
        let is_looking = desk
            .cockpit
            .read_with(cx, |cockpit, _| cockpit.is_surveying(desk.project));
        !is_looking && name(&desk.cockpit, desk, cx).is_some()
    });
    form.update(cx, |form, cx| {
        form.choose(|choices| choices.agent = AgentKind::Shell, cx);
        form.set_place(Place::Worktree, cx);
    });
    frame(cx);
    name(&desk.cockpit, desk, cx).unwrap()
}

#[gpui_kit::test]
fn two_people_on_one_day_get_two_names(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let desk = desk(&shell, cx);
    let mut names = Vec::new();
    let mut last = None;
    for _ in 0..2 {
        let offered = asks_for_a_worktree(&desk, cx);
        click(ids::NEW_SESSION_START, cx);
        let (session, slot) = desk.started(last, cx);
        assert_eq!(branch_of(&slot), offered);
        let own = session.to_string();
        let (day, letters) = offered.rsplit_once('-').unwrap();
        assert_eq!(letters, &own[own.len() - 4..], "{offered}");
        assert_eq!(day.split('-').count(), 2, "{offered}");
        assert!(day.starts_with("task/"), "{offered}");
        names.push(offered);
        last = Some(session);
    }
    assert_ne!(names[0], names[1]);
}

#[gpui_kit::test]
fn a_name_taken_after_the_look_gives_way_to_the_next(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let desk = desk(&shell, cx);
    let offered = asks_for_a_worktree(&desk, cx);
    desk.repo.git(&["switch", "--quiet", "-c", &offered]);
    desk.repo.write("somebody.txt", "of somebody else\n");
    desk.repo.commit_all("somebody");
    desk.repo.git(&["switch", "--quiet", "main"]);
    click(ids::NEW_SESSION_START, cx);
    let (_, slot) = desk.started(None, cx);
    assert_eq!(branch_of(&slot), format!("{offered}-2"));
    assert!(!slot.join("somebody.txt").exists());
}

#[gpui_kit::test]
fn a_hurried_enter_counts_only_for_what_was_chosen_before_it(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let desk = desk(&shell, cx);
    let other = Repo::new();
    let beside = desk.cockpit.update(cx, |cockpit, cx| {
        cockpit.register_project(Project::new("beside", &other.root), cx)
    });
    type Changes = fn(&mut NewSessionForm, ProjectId, &mut Window, &mut Context<NewSessionForm>);
    let changes: [Changes; 3] = [
        |form, beside, _, cx| form.set_project(beside, cx),
        |form, _, _, cx| form.set_place(Place::Folder, cx),
        |form, _, window, cx| form.set_branch("u", window, cx),
    ];
    for change in changes {
        let form = cx.update(|window, cx| {
            let cockpit = desk.cockpit.clone();
            let form = cx.new(|cx| NewSessionForm::new(cockpit, Some(desk.project), window, cx));
            form.update(cx, |form, cx| {
                form.choose(|choices| choices.agent = AgentKind::Shell, cx);
                form.set_place(Place::Worktree, cx);
                form.start(window, cx);
                change(form, beside, window, cx);
            });
            form
        });
        wait_until(cx, "both projects to be read", |cx| {
            desk.cockpit.read_with(cx, |cockpit, _| {
                let is_read = |project| !cockpit.is_surveying(project);
                is_read(desk.project) && is_read(beside)
            })
        });
        form.update(cx, |_, cx| cx.notify());
        frame(cx);
        desk.cockpit.read_with(cx, |cockpit, _| {
            assert!(cockpit.state().sessions().is_empty(), "nobody asked for it");
            assert!(!cockpit.preparing_slot());
        });
    }
}
