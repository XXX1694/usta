#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use ade_core::{AgentKind, Project};
use ade_ui::cockpit::{Choices, GitAction, PanelTab};
use ade_ui::ids;
use gpui_kit::test::TestWindowExt;
use gpui_kit::{TestAppContext, VisualTestContext};

use support::agent::written;
use support::review::FILE;
use support::server::{a_colleague_pushes, push, shared, started, tips};
use support::settings::click;
use support::{cockpit, frame, open, use_plain_shell, wait_until};

#[gpui_kit::test]
fn a_push_behind_the_server_is_repaired_in_one_press(cx: &mut TestAppContext) {
    let (desk, _shell, cx) = started(cx);
    shared(&desk);
    a_colleague_pushes(&desk, "theirs.txt", "theirs\n");
    desk.repo.write("mine.txt", "mine\n");
    desk.repo.commit_all("mine");

    push(&desk, cx);
    assert_eq!(desk.said(cx), "The server has commits you do not have");
    assert!(desk.details(cx).contains("fetch first"));
    cx.update(|window, _| {
        assert!(window.try_find(ids::fault_raw(ids::GIT)).is_none());
    });

    click(ids::fault_main(ids::GIT), cx);
    desk.wait_for_git(cx);
    assert_eq!(desk.note(cx), Some(("Pushed".to_owned(), false)));
    let (mine, there) = tips(&desk);
    assert_eq!(mine, there);
    assert_eq!(desk.repo.read("theirs.txt"), "theirs\n");
}

#[gpui_kit::test]
fn a_conflict_changes_nothing_and_goes_to_the_agent_as_a_draft(cx: &mut TestAppContext) {
    let (desk, shell, cx) = started(cx);
    shared(&desk);
    a_colleague_pushes(&desk, FILE, "theirs\n");
    desk.repo.write(FILE, "mine\n");
    desk.repo.commit_all("mine");

    push(&desk, cx);
    click(ids::fault_main(ids::GIT), cx);
    desk.wait_for_git(cx);
    assert_eq!(desk.said(cx), "Both sides changed the same lines");
    assert_eq!(desk.repo.read(FILE), "mine\n");

    click(ids::fault_main(ids::GIT), cx);
    frame(cx);
    let draft = written(&shell, cx);
    assert!(draft.contains(FILE), "{draft}");
    assert!(draft.contains("Merge origin/main"), "{draft}");
    assert_eq!(desk.note(cx), None, "the draft took its place");
}

#[gpui_kit::test]
fn a_merge_somebody_resolves_survives_an_older_button(cx: &mut TestAppContext) {
    let (desk, _shell, cx) = started(cx);
    shared(&desk);
    a_colleague_pushes(&desk, FILE, "theirs\n");
    desk.repo.write(FILE, "mine\n");
    desk.repo.commit_all("mine");
    push(&desk, cx);
    assert_eq!(desk.said(cx), "The server has commits you do not have");

    desk.repo.git(&["fetch", "--quiet", "origin"]);
    desk.repo.try_git(&["merge", "--no-edit", "origin/main"]);
    desk.repo.write(FILE, "mine and theirs\n");
    desk.repo.git(&["add", "-A"]);
    desk.cockpit.update(cx, |cockpit, cx| {
        let brings = GitAction::BringIn(Box::new(GitAction::Push));
        cockpit.git_act(desk.session, brings, cx)
    });
    desk.wait_for_git(cx);

    assert_eq!(desk.said(cx), "A merge is not finished here");
    assert_eq!(desk.repo.read(FILE), "mine and theirs\n");
    assert!(desk.repo.root.join(".git/MERGE_HEAD").exists());
}

#[gpui_kit::test]
fn a_repository_that_cannot_be_read_does_not_look_unchanged(cx: &mut TestAppContext) {
    let (desk, _shell, cx) = started(cx);
    let told = |cx: &mut VisualTestContext| {
        desk.cockpit.read_with(cx, |cockpit, _| {
            let fault = cockpit.fault_of_reading(desk.session)?;
            Some((fault.headline().to_owned(), fault.details()?.to_owned()))
        })
    };
    assert_eq!(told(cx), None);
    let head = desk.repo.root.join(".git/HEAD");
    let kept = std::fs::read(&head).unwrap();
    std::fs::write(&head, "nonsense").unwrap();
    desk.cockpit
        .update(cx, |cockpit, cx| cockpit.refresh_git(&desk.repo.root, cx));
    wait_until(cx, "the trouble to be told", |cx| told(cx).is_some());
    frame(cx);
    cx.update(|window, _| assert!(window.find(ids::fault(ids::GIT)).visible()));

    std::fs::write(&head, kept).unwrap();
    desk.cockpit
        .update(cx, |cockpit, cx| cockpit.refresh_git(&desk.repo.root, cx));
    wait_until(cx, "the repository to be read again", |cx| {
        told(cx).is_none()
    });
}

#[gpui_kit::test]
fn a_folder_without_git_can_begin_with_it(cx: &mut TestAppContext) {
    ade_git::isolate();
    let (shell, cx) = open(cx, None);
    use_plain_shell(&shell, cx);
    let folder = tempfile::tempdir().unwrap();
    let root = folder.path().canonicalize().unwrap();
    std::fs::write(root.join("app.js"), "app\n").unwrap();
    let cockpit = cockpit(&shell, cx);
    let session = cx.update(|window, cx| {
        cockpit.update(cx, |cockpit, cx| {
            let project = cockpit.register_project(Project::new("loose", &root), cx);
            let choices = Choices::default().of(AgentKind::Shell);
            let session = cockpit.start_session(project, choices, window, cx);
            cockpit.show_panel(PanelTab::Changes, cx);
            session.unwrap()
        })
    });
    wait_until(cx, "the missing git to be noticed", |cx| {
        frame(cx);
        cx.update(|window, _| window.try_find(ids::CHANGES_SET_UP_GIT).is_some())
    });

    click(ids::CHANGES_SET_UP_GIT, cx);

    wait_until(cx, "the new file to show", |cx| {
        cockpit.read_with(cx, |cockpit, _| {
            let session = cockpit.state().session(session).unwrap();
            cockpit
                .git_of(session)
                .is_some_and(|view| view.files.len() == 1)
        })
    });
    assert!(
        !ade_git::has_commits(&root),
        "the first commit is the person's"
    );
}
