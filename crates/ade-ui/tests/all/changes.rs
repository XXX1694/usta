use ade_core::{AgentKind, Project};
use ade_ui::cockpit::{Choices, PanelTab, Review};
use ade_ui::ids;
use gpui_kit::test::TestWindowExt;
use gpui_kit::{TestAppContext, px};

use crate::support::pointer::bounds;
use crate::support::repo::lines;
use crate::support::review::{FILE, desk};
use crate::support::settings::{choose, click, typed};
use crate::support::{cockpit, frame, open, use_plain_shell, wait_until};

#[gpui_kit::test]
fn an_edit_made_by_someone_else_shows_up_and_one_hunk_is_taken_back(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let desk = desk(&shell, cx);
    assert_eq!(desk.view(cx).unwrap().review(), Review::Clean);
    cx.update(|window, _| assert!(window.find(ids::CHANGES_REVIEW).visible()));
    desk.cockpit.read_with(cx, |cockpit, _| {
        let session = cockpit.state().session(desk.session).unwrap();
        assert_eq!(session.branch.as_deref(), Some("main"));
        assert_eq!(session.diff.files, 0);
    });

    let view = desk.edit(cx);
    assert_eq!(view.review(), Review::Uncommitted);
    assert_eq!(view.branch_label(), "main");
    cx.update(|window, _| {
        assert!(window.find(ids::changed_file(FILE)).visible());
    });
    desk.cockpit.read_with(cx, |cockpit, _| {
        let session = cockpit.state().session(desk.session).unwrap();
        assert_eq!(
            (session.diff.files, session.diff.added, session.diff.removed),
            (1, 2, 1)
        );
    });

    let first = view.files[0].hunks[0].old_start;
    click(ids::hunk_revert(FILE, first), cx);
    let left = desk.wait_for(cx, "the hunk to be taken back", |view| {
        view.files.first().is_some_and(|file| file.hunks.len() == 1)
    });
    let text = desk.repo.read(FILE);
    assert!(text.contains("line 2\n") && !text.contains("line two"));
    assert!(text.contains("line 27 and a half"));
    assert_eq!((left.files[0].added, left.files[0].removed), (1, 0));
    assert_eq!(desk.said(cx), "Change discarded");
    cx.update(|window, _| assert!(window.find(ids::CHANGES_NOTE).visible()));
    click(ids::CHANGES_NOTE_CLOSE, cx);
    cx.update(|window, _| assert!(window.try_find(ids::CHANGES_NOTE).is_none()));
}

#[gpui_kit::test]
fn a_file_is_staged_and_committed_from_the_panel(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let desk = desk(&shell, cx);
    desk.edit(cx);
    desk.repo.write("src/extra.txt", "left out\n");
    desk.wait_for(cx, "the second file to show", |view| view.files.len() == 2);
    cx.update(|window, _| {
        assert_eq!(window.find(ids::CHANGES_COMMIT).disabled(), Some(true));
    });

    choose(ids::changed_file_menu(FILE), 2, cx);
    desk.wait_for(cx, "the file to be staged", |view| {
        view.files
            .iter()
            .any(|file| file.path == FILE && file.staged)
    });
    typed(ids::CHANGES_MESSAGE, "Reword the notes", cx);
    click(ids::CHANGES_COMMIT, cx);
    let left = desk.wait_for(cx, "the commit to be made", |view| view.files.len() == 1);

    assert_eq!(left.files[0].path, "src/extra.txt");
    assert_eq!(
        desk.repo.git(&["log", "-1", "--format=%s"]),
        "Reword the notes"
    );
    assert_eq!(
        desk.repo
            .git(&["show", "--stat", "--format=", "HEAD"])
            .lines()
            .count(),
        2
    );
    assert!(
        desk.said(cx).starts_with("Committed as"),
        "{}",
        desk.said(cx)
    );
}

#[gpui_kit::test]
fn a_commit_message_stays_with_the_session_it_was_written_for(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let desk = desk(&shell, cx);
    desk.edit(cx);
    typed(ids::CHANGES_MESSAGE, "Reword the notes", cx);
    cx.update(|window, _| {
        assert_ne!(window.find(ids::CHANGES_COMMIT).disabled(), Some(true));
    });

    let other = cx.update(|window, cx| {
        desk.cockpit.update(cx, |cockpit, cx| {
            let project = cockpit
                .state()
                .session(desk.session)
                .and_then(|session| session.project_id)
                .unwrap();
            let other = cockpit
                .start_session(project, Choices::default().of(AgentKind::Shell), window, cx)
                .expect("the project exists, so the session starts");
            cockpit.show_panel(PanelTab::Changes, cx);
            other
        })
    });
    frame(cx);
    wait_until(cx, "the second session to show the same edit", |cx| {
        desk.cockpit.read_with(cx, |cockpit, _| {
            cockpit
                .state()
                .session(other)
                .and_then(|session| cockpit.git_of(session))
                .is_some_and(|view| !view.files.is_empty())
        })
    });
    cx.update(|window, _| {
        assert_eq!(window.find(ids::CHANGES_COMMIT).disabled(), Some(true));
    });

    cx.update(|_, cx| {
        desk.cockpit
            .update(cx, |cockpit, cx| cockpit.open_session(desk.session, cx));
    });
    frame(cx);
    cx.update(|window, _| {
        assert_ne!(window.find(ids::CHANGES_COMMIT).disabled(), Some(true));
    });
}

#[gpui_kit::test]
fn a_folder_without_git_keeps_the_plain_list_of_edits(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    use_plain_shell(&shell, cx);
    let folder = tempfile::tempdir().unwrap();
    let cockpit = cockpit(&shell, cx);
    let session = cx.update(|window, cx| {
        cockpit.update(cx, |cockpit, cx| {
            let project = cockpit.register_project(Project::new("loose", folder.path()), cx);
            let session = cockpit
                .start_session(project, Choices::default().of(AgentKind::Shell), window, cx)
                .unwrap();
            cockpit.show_panel(PanelTab::Changes, cx);
            session
        })
    });
    frame(cx);
    cx.run_until_parked();
    frame(cx);
    cockpit.read_with(cx, |cockpit, _| {
        let session = cockpit.state().session(session).unwrap();
        assert!(cockpit.git_of(session).is_none());
        assert_eq!(session.branch, None);
    });
    cx.update(|window, _| {
        assert!(window.try_find(ids::CHANGES_REVIEW).is_none());
        assert!(window.try_find(ids::CHANGES_MESSAGE).is_none());
        assert!(window.try_find(ids::CHANGES_COMMIT).is_none());
    });
}

#[gpui_kit::test]
fn one_button_leads_and_the_rest_stands_behind_the_dots(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let desk = desk(&shell, cx);
    cx.update(|window, _| {
        assert!(window.try_find(ids::CHANGES_COMMIT).is_none());
        assert!(window.try_find(ids::CHANGES_MESSAGE).is_none());
        assert!(window.try_find(ids::CHANGES_MORE).is_none());
        let server = window.find(ids::CHANGES_OPEN_PR);
        assert_eq!(server.label(), Some("Add a server…"));
    });

    desk.edit(cx);
    frame(cx);
    cx.update(|window, _| {
        assert!(window.find(ids::CHANGES_COMMIT).visible());
        assert!(window.find(ids::CHANGES_MESSAGE).visible());
        assert!(window.try_find(ids::CHANGES_OPEN_PR).is_none());
    });
    choose(ids::CHANGES_MORE, 1, cx);
    cx.update(|window, _| {
        assert!(window.find(ids::QUESTION_NAME).visible(), "it asks where");
    });
}

#[gpui_kit::test]
fn all_edits_are_discarded_after_a_question_and_come_back(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let desk = desk(&shell, cx);
    desk.edit(cx);
    let edited = desk.repo.read(FILE);
    desk.repo.write("src/extra.txt", "new\n");
    desk.wait_for(cx, "both files", |view| view.files.len() == 2);

    choose(ids::CHANGES_MORE, 2, cx);
    assert_eq!(desk.repo.read(FILE), edited, "it asks first");
    click(ids::QUESTION_ANSWER, cx);
    desk.wait_for(cx, "nothing to be left", |view| view.files.is_empty());
    assert!(!desk.repo.root.join("src/extra.txt").exists());

    click(ids::CHANGES_UNDO, cx);
    desk.wait_for(cx, "both files to come back", |view| view.files.len() == 2);
    assert_eq!(desk.repo.read(FILE), edited);
    assert_eq!(desk.repo.read("src/extra.txt"), "new\n");
}

#[gpui_kit::test]
fn who_stands_on_no_branch_makes_one(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let desk = desk(&shell, cx);
    desk.repo.git(&["checkout", "--quiet", "--detach"]);
    desk.wait_for(cx, "no branch", |view| view.snapshot.branch.is_none());
    frame(cx);
    click(ids::CHANGES_BEGIN_BRANCH, cx);
    typed(ids::QUESTION_NAME, "coupons", cx);
    click(ids::QUESTION_ANSWER, cx);
    desk.wait_for(cx, "the new branch", |view| {
        view.snapshot.branch.as_deref() == Some("coupons")
    });
}

#[gpui_kit::test]
fn the_list_of_files_leads_to_each_of_them(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let desk = desk(&shell, cx);
    desk.edit(cx);
    cx.update(|window, _| {
        let index = window.try_find(ids::CHANGES_INDEX);
        assert!(index.is_none(), "one file needs no list");
    });
    let path = |at: usize| format!("src/part_{at:02}.txt");
    for at in 0..14 {
        desk.repo.write(&path(at), &lines(30));
    }
    desk.wait_for(cx, "all files", |view| view.files.len() == 15);
    frame(cx);
    assert!(bounds(cx, ids::CHANGES_INDEX).is_some());
    let third = ids::index_file(&path(3));
    assert!(bounds(cx, third.clone()).is_none(), "many stand folded");

    click(ids::CHANGES_INDEX, cx);
    click(third, cx);
    frame(cx);
    let page = bounds(cx, ids::CHANGES_SCROLL).unwrap();
    let file = bounds(cx, ids::changed_file(&path(3))).unwrap();
    assert!((file.top() - page.top()).abs() < px(2.), "{file:?}");
}

#[gpui_kit::test]
fn a_folder_that_is_not_watched_says_so_and_a_click_reads_it_anew(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let desk = desk(&shell, cx);
    cx.update(|window, _| assert!(window.try_find(ids::CHANGES_NOT_FOLLOWED).is_none()));
    let root = desk.cockpit.read_with(cx, |cockpit, _| {
        let session = cockpit.state().session(desk.session).unwrap();
        session.project_root.clone()
    });
    desk.cockpit
        .update(cx, |cockpit, cx| cockpit.git_is_not_watched(&root, cx));
    frame(cx);
    cx.update(|window, _| assert!(window.find(ids::CHANGES_NOT_FOLLOWED).visible()));
    desk.repo.write(FILE, "all of it anew\n");
    click(ids::CHANGES_READ_ANEW, cx);
    desk.wait_for(cx, "the edit to show after the click", |view| {
        view.files.len() == 1
    });
    cx.update(|window, _| assert!(window.find(ids::CHANGES_NOT_FOLLOWED).visible()));
}

#[gpui_kit::test]
fn a_note_the_button_already_said_does_not_hide_that_the_folder_is_not_watched(
    cx: &mut TestAppContext,
) {
    let (shell, cx) = open(cx, None);
    let desk = desk(&shell, cx);
    desk.edit(cx);
    typed(ids::CHANGES_MESSAGE, "Reword the notes", cx);
    click(ids::CHANGES_COMMIT, cx);
    desk.wait_for(cx, "the commit to be made", |view| view.files.is_empty());
    assert!(desk.said(cx).starts_with("Committed as"));
    let root = desk.cockpit.read_with(cx, |cockpit, _| {
        let session = cockpit.state().session(desk.session).unwrap();
        session.project_root.clone()
    });
    desk.cockpit
        .update(cx, |cockpit, cx| cockpit.git_is_not_watched(&root, cx));
    frame(cx);
    cx.update(|window, _| {
        assert!(window.try_find(ids::CHANGES_NOTE).is_none());
        assert!(window.find(ids::CHANGES_NOT_FOLLOWED).visible());
    });
}
