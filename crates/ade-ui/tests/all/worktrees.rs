use ade_core::{AgentKind, Effort};
use ade_project::{Config, Run};
use ade_ui::cockpit::{PanelTab, Review};
use ade_ui::new_session::{NewSessionForm, Place};
use ade_ui::{ids, prefs};
use gpui_kit::component::WindowExt as _;
use gpui_kit::test::TestWindowExt;
use gpui_kit::{AppContext as _, TestAppContext, VisualTestContext, point};

use crate::support::repo::{commit_all, write};
use crate::support::settings::click;
use crate::support::yard::{branch_of, desk};
use crate::support::{frame, open, use_fake_agent, wait_until};

#[gpui_kit::test]
fn a_session_works_in_its_own_worktree_and_the_merged_one_is_used_again(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let desk = desk(&shell, cx);

    assert!(desk.start("usta/first", cx));
    let (first, slot) = desk.started(None, cx);
    assert!(slot.starts_with(desk.pool()), "{}", slot.display());
    assert!(slot.ends_with("slot-1"));
    assert_eq!(branch_of(&slot), "usta/first");
    assert_eq!(branch_of(&desk.repo.root), "main");
    assert_eq!(
        std::fs::read_to_string(slot.join("cache/warm.bin")).unwrap(),
        "warm\n"
    );
    desk.cockpit.read_with(cx, |cockpit, _| {
        let session = cockpit.state().session(first).unwrap();
        assert_eq!(session.project_id, Some(desk.project));
        assert_eq!(session.branch.as_deref(), Some("usta/first"));
        assert!(!cockpit.can_merge_slot(first));
    });

    write(&slot, "cache/built.bin", "built\n");
    write(&slot, "src/app.txt", "app, improved\n");
    commit_all(&slot, "improve the app");
    wait_until(cx, "the worktree to be ready to merge", |cx| {
        desk.cockpit
            .read_with(cx, |cockpit, _| cockpit.can_merge_slot(first))
    });
    desk.cockpit.update(cx, |cockpit, cx| {
        let session = cockpit.state().session(first).unwrap().clone();
        assert_eq!(
            cockpit.git_of(&session).unwrap().review(),
            Review::ReadyToMerge
        );
        cockpit.show_panel(PanelTab::Changes, cx);
    });
    frame(cx);
    click(ids::CHANGES_MERGE_SLOT, cx);
    cx.update(|window, cx| window.press("enter", cx));
    wait_until(cx, "the merge to land in the project folder", |cx| {
        frame(cx);
        desk.repo.read("src/app.txt") == "app, improved\n"
    });
    wait_until(cx, "the merge to be reported", |cx| {
        desk.cockpit.read_with(cx, |cockpit, _| {
            cockpit
                .git_note(first)
                .is_some_and(|note| note.is_done && note.text.starts_with("Merged into main"))
        })
    });
    desk.cockpit
        .update(cx, |cockpit, cx| assert!(cockpit.merge_slot(first, cx)));
    wait_until(cx, "the second merge to find nothing", |cx| {
        desk.cockpit.read_with(cx, |cockpit, _| {
            let note = cockpit.git_note(first);
            note.is_some_and(|note| note.text.contains("already has") && !note.is_done)
        })
    });

    desk.finish(first, cx);
    assert!(desk.start("usta/second", cx));
    let (second, again) = desk.started(Some(first), cx);
    assert_ne!(second, first);
    assert_eq!(again, slot);
    assert_eq!(branch_of(&slot), "usta/second");
    assert_eq!(
        std::fs::read_to_string(slot.join("cache/built.bin")).unwrap(),
        "built\n"
    );
    assert_eq!(
        std::fs::read_to_string(slot.join("src/app.txt")).unwrap(),
        "app, improved\n"
    );
    wait_until(cx, "the list of worktrees to be read", |cx| {
        desk.cockpit.read_with(cx, |cockpit, _| {
            cockpit.worktrees(desk.project).is_some_and(|known| {
                known.slots.len() == 1 && known.slots[0].slot.holder == Some(second.to_string())
            })
        })
    });
}

#[gpui_kit::test]
fn an_edit_in_the_first_worktree_shows_without_other_news(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let desk = desk(&shell, cx);
    desk.cockpit.update(cx, |cockpit, cx| {
        cockpit.review_worktrees(desk.project, false, cx);
    });
    wait_until(cx, "the project to be known without worktrees", |cx| {
        desk.cockpit.read_with(cx, |cockpit, _| {
            cockpit
                .worktrees(desk.project)
                .is_some_and(|known| known.repository && known.slots.is_empty())
        })
    });

    assert!(desk.start("usta/first", cx));
    let (session, slot) = desk.started(None, cx);
    write(&slot, "src/app.txt", "app, improved\n");
    wait_until(cx, "the edit to show in Changes", |cx| {
        desk.cockpit.read_with(cx, |cockpit, _| {
            let session = cockpit.state().session(session).unwrap();
            cockpit
                .git_of(session)
                .is_some_and(|view| view.files.len() == 1)
        })
    });
}

#[gpui_kit::test]
fn the_dialog_offers_a_worktree_runs_the_approved_setup_and_explains_a_refusal(
    cx: &mut TestAppContext,
) {
    let (shell, cx) = open(cx, None);
    let desk = desk(&shell, cx);
    let run = Run {
        setup: Some("echo warmed > setup.log".to_owned()),
        ..Run::default()
    };
    let config = Config {
        run: run.clone(),
        ..Config::default()
    };
    config.save(&desk.repo.root).unwrap();
    desk.cockpit.update(cx, |cockpit, cx| {
        cockpit.refresh_setup(desk.project, cx);
        cockpit.approve_run(desk.project, run, cx);
    });
    frame(cx);

    let form = cx.update(|window, cx| {
        let cockpit = desk.cockpit.clone();
        let form = cx.new(|cx| NewSessionForm::new(cockpit, Some(desk.project), window, cx));
        ade_ui::new_session::show(form.clone(), window, cx);
        form
    });
    wait_until(cx, "the project to be known as a repository", |cx| {
        desk.cockpit.read_with(cx, |cockpit, _| {
            cockpit
                .worktrees(desk.project)
                .is_some_and(|known| known.repository)
        })
    });
    cx.update(|window, _| {
        assert!(window.find(ids::NEW_SESSION_PLACE).visible());
        assert!(window.try_find(ids::NEW_SESSION_BRANCH).is_none());
        assert!(window.try_find(ids::NEW_SESSION_SETUP).is_none());
    });
    form.read_with(cx, |form, cx| assert_eq!(form.place(cx), Place::Folder));

    cx.update(|window, cx| {
        form.update(cx, |form, cx| {
            form.choose(|choices| choices.agent = AgentKind::Shell, cx);
            form.set_place(Place::Worktree, cx);
            form.set_branch("not a branch", window, cx);
        });
    });
    frame(cx);
    cx.update(|window, _| {
        assert!(window.find(ids::NEW_SESSION_BRANCH).visible());
        assert!(window.find(ids::NEW_SESSION_SETUP).visible());
    });
    click(ids::NEW_SESSION_START, cx);
    wait_until(cx, "the refusal to be explained", |cx| {
        desk.problem(cx).is_some()
    });
    assert!(
        desk.problem(cx).unwrap().contains("does not fit a branch"),
        "{:?}",
        desk.problem(cx)
    );
    cx.update(|window, _| {
        assert!(window.find(ids::fault(ids::NEW_SESSION_FAULT)).visible());
        assert!(window.find(ids::NEW_SESSION_FORM).visible());
    });
    desk.cockpit.read_with(cx, |cockpit, _| {
        assert!(cockpit.state().sessions().is_empty())
    });

    cx.update(|window, cx| {
        form.update(cx, |form, cx| form.set_branch("usta/dialog", window, cx));
    });
    click(ids::NEW_SESSION_SETUP, cx);
    click(ids::NEW_SESSION_START, cx);
    let (_, slot) = desk.started(None, cx);
    assert_eq!(branch_of(&slot), "usta/dialog");
    assert_eq!(desk.problem(cx), None);
    wait_until(cx, "the setup command to run in the worktree", |_| {
        slot.join("setup.log").exists()
    });
    assert!(!desk.repo.root.join("setup.log").exists());
    frame(cx);
    cx.update(|window, _| assert!(window.try_find(ids::NEW_SESSION_FORM).is_none()));
    assert!(desk.home.path().exists());
}

#[gpui_kit::test]
fn removing_unused_worktrees_while_a_session_starts_leaves_its_worktree_alone(
    cx: &mut TestAppContext,
) {
    let (shell, cx) = open(cx, None);
    let desk = desk(&shell, cx);
    let tidy = |cx: &mut VisualTestContext| {
        desk.cockpit.update(cx, |cockpit, cx| {
            cockpit.tidy_worktrees(desk.project, cx).detach()
        });
    };

    assert!(desk.start("usta/racing", cx));
    tidy(cx);
    let (session, slot) = desk.started(None, cx);
    frame(cx);
    assert!(slot.is_dir());
    assert_eq!(branch_of(&slot), "usta/racing");

    tidy(cx);
    frame(cx);
    assert!(slot.is_dir());
    desk.cockpit.read_with(cx, |cockpit, _| {
        let known = cockpit.worktrees(desk.project).unwrap();
        assert_eq!(
            known.slots[0].slot.holder.as_deref(),
            Some(session.to_string().as_str())
        );
    });
}

#[gpui_kit::test]
fn enter_with_a_branch_starts_the_worktree_and_the_dialog_stays_until_it_is_ready(
    cx: &mut TestAppContext,
) {
    let (shell, cx) = open(cx, None);
    let desk = desk(&shell, cx);
    use_fake_agent(&shell, desk.home.path(), cx);
    cx.update(|window, cx| {
        prefs::change(cx, |prefs| prefs.orchestrator = false);
        ade_ui::new_session::open(&desk.cockpit, Some(desk.project), window, cx);
    });
    wait_until(cx, "the choice of a worktree", |cx| {
        cx.update(|window, _| window.try_find(ids::NEW_SESSION_PLACE).is_some())
    });
    cx.update(|window, cx| {
        let tabs = window.find(ids::NEW_SESSION_PLACE).bounds();
        let worktree = point(tabs.size.width * 0.75, tabs.size.height / 2.);
        window.click_at(ids::NEW_SESSION_PLACE, worktree, cx);
    });
    frame(cx);
    cx.update(|window, cx| {
        window.click(ids::NEW_SESSION_BRANCH, cx);
        window.input("usta/typed", cx);
        window.press("enter", cx);
    });
    let shown = |cx: &mut VisualTestContext| cx.update(|window, cx| window.has_active_dialog(cx));
    let preparing = |cx: &mut VisualTestContext| {
        desk.cockpit
            .read_with(cx, |cockpit, _| cockpit.preparing_slot())
    };
    assert!(preparing(cx), "Enter starts the worktree");
    for key in ["escape", "enter"] {
        cx.update(|window, cx| {
            window.press(key, cx);
            window.render_frame(cx);
        });
        assert!(preparing(cx));
        assert!(shown(cx), "{key} leaves the dialog open");
    }

    let (session, slot) = desk.started(None, cx);
    assert_eq!(branch_of(&slot), "usta/typed");
    frame(cx);
    assert!(!shown(cx));
    desk.cockpit.read_with(cx, |cockpit, _| {
        assert_eq!(cockpit.state().sessions().len(), 1);
        let session = cockpit.state().session(session).unwrap();
        assert_eq!(session.agent, AgentKind::Claude);
        assert_eq!(session.model.as_deref(), Some("Opus"));
        assert_eq!(session.effort, Some(Effort::High));
        assert!(!session.orchestrates);
    });
}

#[gpui_kit::test]
fn a_pull_request_rests_until_the_branch_has_a_commit(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let desk = desk(&shell, cx);
    let server = desk.repo.base.join("server.git");
    let server = server.to_string_lossy();
    desk.repo.git(&["init", "--quiet", "--bare", &server]);
    desk.repo.git(&["remote", "add", "origin", &server]);
    assert!(desk.start("usta/first", cx));
    let (_, slot) = desk.started(None, cx);
    desk.cockpit
        .update(cx, |cockpit, cx| cockpit.show_panel(PanelTab::Changes, cx));
    let rests = |cx: &mut VisualTestContext| {
        frame(cx);
        cx.update(|window, _| {
            let button = window.try_find(ids::CHANGES_OPEN_PR);
            button.map(|button| button.disabled() == Some(true))
        })
    };
    wait_until(cx, "the foot", |cx| {
        cx.update(|window, _| window.try_find(ids::CHANGES_REVIEW).is_some())
    });
    assert_eq!(rests(cx), None, "a worktree without work has no next step");
    write(&slot, "src/app.txt", "app, improved\n");
    commit_all(&slot, "improve the app");
    wait_until(cx, "the commit to be seen", |cx| rests(cx) == Some(false));
}

#[gpui_kit::test]
fn a_session_from_a_commit_begins_at_that_commit(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let desk = desk(&shell, cx);
    let old = ade_git::find_commit(&desk.repo.root, "HEAD").unwrap();
    desk.repo.write("src/app.txt", "newer\n");
    desk.repo.commit_all("newer");

    assert!(desk.start_from("usta/from-there", Some(old), cx));
    let (_, slot) = desk.started(None, cx);
    let at = ade_git::find_commit(&slot, "HEAD").unwrap();
    assert_eq!(at, old);
    assert_eq!(branch_of(&slot), "usta/from-there");

    assert!(desk.start_from("main", Some(old), cx));
    wait_until(cx, "the name to be refused", |cx| {
        desk.problem(cx).is_some()
    });
    let said = desk.problem(cx).unwrap();
    assert!(said.contains("exists already"), "{said}");
    assert_eq!(branch_of(&desk.repo.root), "main");
}
