#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::sync::Arc;

use ade_core::{AgentKind, Project, SessionId};
use ade_ui::cockpit::{Choices, Cockpit, GitView, PanelTab, Review};
use ade_ui::{Shell, ids};
use gpui_kit::test::TestWindowExt;
use gpui_kit::{Entity, TestAppContext, VisualTestContext, px, size};

use support::repo::{Repo, lines};
use support::settings::{choose, click, typed};
use support::{cockpit, frame, open, use_plain_shell, wait_until};

const FILE: &str = "src/notes.txt";

struct Desk {
    repo: Repo,
    cockpit: Entity<Cockpit>,
    session: SessionId,
}

impl Desk {
    fn view(&self, cx: &mut VisualTestContext) -> Option<Arc<GitView>> {
        self.cockpit.read_with(cx, |cockpit, _| {
            let session = cockpit.state().session(self.session)?;
            cockpit.git_of(session).cloned()
        })
    }

    fn wait_for(
        &self,
        cx: &mut VisualTestContext,
        what: &str,
        done: impl Fn(&GitView) -> bool,
    ) -> Arc<GitView> {
        wait_until(cx, what, |cx| self.view(cx).is_some_and(|view| done(&view)));
        self.view(cx).unwrap()
    }

    fn edit(&self, cx: &mut VisualTestContext) -> Arc<GitView> {
        let edited = lines(30)
            .replace("line 2\n", "line two\n")
            .replace("line 27\n", "line 27\nline 27 and a half\n");
        self.repo.write(FILE, &edited);
        self.wait_for(cx, "the edit to show", |view| {
            view.files.first().is_some_and(|file| file.hunks.len() == 2)
        })
    }
}

fn desk(shell: &Entity<Shell>, cx: &mut VisualTestContext) -> Desk {
    use_plain_shell(shell, cx);
    let repo = Repo::new();
    repo.write(FILE, &lines(30));
    repo.commit_all("notes");
    let cockpit = cockpit(shell, cx);
    let session = cx.update(|window, cx| {
        cockpit.update(cx, |cockpit, cx| {
            let project = cockpit.register_project(Project::new("harbor", &repo.root), cx);
            let session = cockpit
                .start_session(project, Choices::default().of(AgentKind::Shell), window, cx)
                .expect("the project exists, so the session starts");
            cockpit.show_panel(PanelTab::Changes, cx);
            session
        })
    });
    frame(cx);
    let desk = Desk {
        repo,
        cockpit,
        session,
    };
    desk.wait_for(cx, "the repository to be read", |_| true);
    desk
}

fn note(desk: &Desk, cx: &mut VisualTestContext) -> String {
    desk.cockpit.read_with(cx, |cockpit, _| {
        cockpit
            .git_note(desk.session)
            .map(|note| note.text.clone())
            .unwrap_or_default()
    })
}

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
        assert!(window.find(ids::CHANGES_BRANCH).visible());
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
    assert!(note(&desk, cx).starts_with("Undone"), "{}", note(&desk, cx));
    cx.update(|window, _| assert!(window.find(ids::CHANGES_NOTE).visible()));
    click(ids::CHANGES_NOTE_CLOSE, cx);
    cx.update(|window, _| assert!(window.try_find(ids::CHANGES_NOTE).is_none()));
}

#[gpui_kit::test]
fn a_comment_on_a_line_lands_in_the_message_box_and_is_not_sent(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let desk = desk(&shell, cx);
    let view = desk.edit(cx);
    let hunk = &view.files[0].hunks[1];
    let at = hunk
        .lines
        .iter()
        .position(|line| line.text.contains("and a half"))
        .unwrap();
    let line = hunk.lines[at].new_line.unwrap();

    click(ids::diff_line(FILE, hunk.old_start, at), cx);
    cx.update(|window, _| {
        assert!(window.find(ids::COMMENT_BOX).visible());
        assert_eq!(window.find(ids::COMMENT_SEND).disabled(), Some(true));
    });
    typed(ids::COMMENT_INPUT, "say why this is here", cx);
    click(ids::COMMENT_SEND, cx);

    let written = shell.read_with(cx, |shell, cx| {
        shell.session().read(cx).composer().read(cx).value()
    });
    assert_eq!(written, format!("@{FILE}:{line} say why this is here"));
    cx.update(|window, _| assert!(window.try_find(ids::COMMENT_BOX).is_none()));
    desk.cockpit.read_with(cx, |cockpit, _| {
        let session = cockpit.state().session(desk.session).unwrap();
        assert!(session.prompt.is_empty());
    });

    click(ids::diff_line(FILE, hunk.old_start, at), cx);
    typed(ids::COMMENT_INPUT, "and one more", cx);
    cx.update(|window, cx| window.press("enter", cx));
    frame(cx);
    let written = shell.read_with(cx, |shell, cx| {
        shell.session().read(cx).composer().read(cx).value()
    });
    assert_eq!(
        written,
        format!("@{FILE}:{line} say why this is here\n@{FILE}:{line} and one more")
    );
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

    choose(ids::changed_file_menu(FILE), 1, cx);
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
        note(&desk, cx).starts_with("Committed as"),
        "{}",
        note(&desk, cx)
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
fn the_diff_can_be_read_side_by_side_and_a_file_can_be_put_aside(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let desk = desk(&shell, cx);
    let view = desk.edit(cx);
    let hunk = view.files[0].hunks[0].old_start;
    let panel = shell.read_with(cx, |shell, _| shell.panel().clone());

    click(ids::CHANGES_VIEW, cx);
    assert!(panel.read_with(cx, |panel, _| panel.shows_split()));
    cx.update(|window, _| {
        assert!(window.find(ids::diff_line(FILE, hunk, 0)).visible());
        assert!(window.find(ids::hunk_revert(FILE, hunk)).visible());
    });

    click(ids::viewed(FILE), cx);
    cx.update(|window, _| {
        assert!(window.find(ids::changed_file(FILE)).visible());
        assert!(window.try_find(ids::hunk_revert(FILE, hunk)).is_none());
    });
    click(ids::CHANGES_VIEW, cx);
    assert!(!panel.read_with(cx, |panel, _| panel.shows_split()));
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
fn a_file_is_discarded_from_its_menu_after_a_question(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let desk = desk(&shell, cx);
    desk.edit(cx);

    choose(ids::changed_file_menu(FILE), 2, cx);
    cx.update(|window, _| {
        assert_eq!(window.find(ids::QUESTION_ANSWER).focused(), Some(true));
    });
    for key in ["shift-tab", "enter"] {
        cx.update(|window, cx| window.press(key, cx));
        frame(cx);
    }
    cx.update(|window, _| assert!(window.try_find(ids::QUESTION_CANCEL).is_none()));
    assert!(
        desk.repo.read(FILE).contains("line two"),
        "Enter on Cancel keeps the file"
    );

    choose(ids::changed_file_menu(FILE), 2, cx);
    cx.update(|window, cx| window.press("enter", cx));
    desk.wait_for(cx, "the file to be discarded", |view| view.files.is_empty());

    assert_eq!(desk.repo.read(FILE), lines(30));
    assert!(note(&desk, cx).starts_with("Undone"), "{}", note(&desk, cx));
}

#[gpui_kit::test]
fn a_long_folder_gives_way_to_the_name_and_the_controls_of_a_file(cx: &mut TestAppContext) {
    const DEEP: &str = "packages/checkout/src/features/payment/presentation/widgets/total.rs";
    let (shell, cx) = open(cx, None);
    let desk = desk(&shell, cx);
    desk.repo.write(DEEP, "one\n");
    desk.wait_for(cx, "the new file to show", |view| {
        view.files.iter().any(|file| file.path == DEEP)
    });
    for (width, height) in [(1440., 900.), (1000., 700.), (880., 640.)] {
        cx.simulate_resize(size(px(width), px(height)));
        frame(cx);
        frame(cx);
        cx.update(|window, _| {
            let row = window.find(ids::changed_file(DEEP)).bounds();
            let name = window.find(ids::changed_file_name(DEEP)).bounds();
            let viewed = window.find(ids::viewed(DEEP)).bounds();
            let menu = window.find(ids::changed_file_menu(DEEP)).bounds();
            assert!(name.right() <= viewed.left(), "at {width}");
            assert!(viewed.right() <= menu.left(), "at {width}");
            assert!(menu.right() <= row.right(), "at {width}");
        });
    }
}

#[gpui_kit::test]
fn a_file_marked_viewed_opens_again_when_it_changes(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let desk = desk(&shell, cx);
    let view = desk.edit(cx);
    let first = view.files[0].hunks[0].old_start;
    cx.update(|window, _| assert!(window.find(ids::hunk_revert(FILE, first)).visible()));

    click(ids::viewed(FILE), cx);
    cx.update(|window, _| assert!(window.try_find(ids::hunk_revert(FILE, first)).is_none()));

    let again = desk.repo.read(FILE).replace("line 14\n", "line fourteen\n");
    desk.repo.write(FILE, &again);
    desk.wait_for(cx, "the later edit to show", |view| {
        view.files.first().is_some_and(|file| file.hunks.len() == 3)
    });
    frame(cx);
    cx.update(|window, _| assert!(window.find(ids::hunk_revert(FILE, first)).visible()));
}

#[gpui_kit::test]
fn undoing_the_only_hunk_of_a_new_file_asks_before_the_file_goes(cx: &mut TestAppContext) {
    const FRESH: &str = "src/fresh.txt";
    let (shell, cx) = open(cx, None);
    let desk = desk(&shell, cx);
    desk.repo.write(FRESH, "one\ntwo\n");
    let view = desk.wait_for(cx, "the new file to show", |view| {
        view.files.iter().any(|file| file.path == FRESH)
    });
    let fresh = view.files.iter().find(|file| file.path == FRESH).unwrap();

    click(ids::hunk_revert(FRESH, fresh.hunks[0].old_start), cx);
    frame(cx);
    assert_eq!(desk.repo.read(FRESH), "one\ntwo\n");

    cx.update(|window, cx| window.press("enter", cx));
    wait_until(cx, "the file to be discarded", |cx| {
        frame(cx);
        !desk.repo.root.join(FRESH).exists()
    });
    assert!(note(&desk, cx).starts_with("Undone"), "{}", note(&desk, cx));
}
