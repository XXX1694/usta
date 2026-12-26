use std::path::{Path, PathBuf};

use ade_core::{Base, SessionId, Store};
use ade_ui::cockpit::{Choices, SlotStart};
use ade_ui::ids;
use ade_ui::project::ProjectTab;
use gpui_kit::test::TestWindowExt;
use gpui_kit::{TestAppContext, VisualTestContext};
use serde_json::json;

use crate::support::pointer::{bounds, click_on};
use crate::support::wakeups::{UNTIL_IT_STANDS, pass};
use crate::support::yard::{Desk, desk, quitting_agent};
use crate::support::{frame, open, project, wait_until};

const FILE: &str = "dev.sqlite3";
const ENV: &str = "FAR_URL=postgres://app@db.example.com/harbor\n";

fn puts(file: &Path, name: &str) {
    let base = Store::open(file).unwrap();
    base.upsert_project(&project(name)).unwrap();
}

fn many_in(file: &Path) -> usize {
    Store::open(file).unwrap().projects().unwrap().len()
}

fn starts(
    desk: &Desk,
    branch: &str,
    after: Option<SessionId>,
    cx: &mut VisualTestContext,
) -> (SessionId, PathBuf) {
    let wanted = SlotStart {
        project: desk.project,
        choices: Choices::default(),
        branch: branch.to_owned(),
        from: None,
        setup: false,
        task: None,
    };
    let starts = cx.update(|window, cx| {
        desk.cockpit
            .update(cx, |cockpit, cx| cockpit.start_in_slot(wanted, window, cx))
    });
    assert!(starts);
    desk.started(after, cx)
}

#[gpui_kit::test]
fn two_worktrees_do_not_spoil_the_base_of_each_other(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let desk = desk(&shell, cx);
    desk.repo
        .write(".gitignore", "cache/\nsetup.log\n*.sqlite3\n");
    desk.repo.commit_all("ignore the base");
    let common = desk.repo.root.join(FILE);
    puts(&common, "harbor");
    quitting_agent(&shell, &desk.repo.base, cx);

    let (one, first) = starts(&desk, "usta/one", None, cx);
    assert!(!first.join(FILE).exists(), "nothing is copied unasked");

    let bases = vec![Base::File {
        path: FILE.to_owned(),
    }];
    desk.cockpit.update(cx, |cockpit, cx| {
        cockpit.gives_every_copy_a_base(desk.project, bases.clone(), cx);
    });
    wait_until(cx, "the answer to be kept", |cx| {
        desk.cockpit.read_with(cx, |cockpit, _| {
            let setup = cockpit.setup(desk.project);
            setup.is_some_and(|setup| setup.approved_bases == bases)
        })
    });
    let (_, second) = starts(&desk, "usta/two", Some(one), cx);
    let own = second.join(FILE);
    assert_eq!(many_in(&own), 1, "with the data of the common one");
    puts(&own, "ledger");
    assert_eq!((many_in(&own), many_in(&common)), (2, 1));
}

#[gpui_kit::test]
fn nobody_begins_in_a_worktree_whose_base_cannot_be_written_down(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let desk = desk(&shell, cx);
    desk.repo
        .write(".gitignore", "cache/\nsetup.log\n*.sqlite3\n");
    desk.repo.commit_all("ignore the base");
    puts(&desk.repo.root.join(FILE), "harbor");
    quitting_agent(&shell, &desk.repo.base, cx);
    let (_, first) = starts(&desk, "usta/one", None, cx);
    let bases = vec![Base::File {
        path: FILE.to_owned(),
    }];
    desk.cockpit.update(cx, |cockpit, cx| {
        cockpit.gives_every_copy_a_base(desk.project, bases.clone(), cx);
    });
    wait_until(cx, "the answer to be kept", |cx| {
        desk.cockpit.read_with(cx, |cockpit, _| {
            let setup = cockpit.setup(desk.project);
            setup.is_some_and(|setup| setup.approved_bases == bases)
        })
    });
    std::fs::create_dir(first.with_file_name("slot-2.base.json")).unwrap();
    let wanted = SlotStart {
        project: desk.project,
        choices: Choices::default(),
        branch: "usta/two".to_owned(),
        from: None,
        setup: false,
        task: None,
    };
    let starts = cx.update(|window, cx| {
        desk.cockpit
            .update(cx, |cockpit, cx| cockpit.start_in_slot(wanted, window, cx))
    });
    assert!(starts);
    wait_until(cx, "the window to say no", |cx| {
        desk.cockpit.read_with(cx, |cockpit, _| {
            cockpit.slot_problem(desk.project).is_some()
        })
    });
    let sessions = desk
        .cockpit
        .read_with(cx, |cockpit, _| cockpit.state().sessions().len());
    assert_eq!(sessions, 1, "no agent works beside the common base");
}

#[gpui_kit::test]
fn the_page_of_the_project_asks_and_says_what_it_does_not_know(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let desk = desk(&shell, cx);
    let root = desk.repo.root.clone();
    desk.repo.write(".gitignore", ".env\n*.sqlite3\n");
    desk.repo.commit_all("ignore the base");
    desk.repo.write(".env", ENV);
    puts(&root.join(FILE), "harbor");
    let view = shell.read_with(cx, |shell, _| shell.project().clone());
    desk.cockpit
        .update(cx, |cockpit, cx| cockpit.open_project(desk.project, cx));
    frame(cx);
    view.update(cx, |view, cx| view.show(ProjectTab::Worktrees, cx));
    wait_until(cx, "the base to be found", |cx| {
        frame(cx);
        bounds(cx, ids::base(FILE)).is_some()
    });
    assert!(bounds(cx, ids::unsure_base("FAR_URL")).is_some());
    pass(UNTIL_IT_STANDS, cx);
    let switch = bounds(cx, ids::BASES_SWITCH).unwrap();
    click_on(cx, switch.center());
    let approved = |cx: &mut VisualTestContext| {
        desk.cockpit.read_with(cx, |cockpit, _| {
            let setup = cockpit.setup(desk.project);
            setup.map_or(0, |setup| setup.approved_bases.len())
        })
    };
    wait_until(cx, "it to be on", |cx| approved(cx) == 1);
    pass(UNTIL_IT_STANDS, cx);
    click_on(cx, switch.center());
    wait_until(cx, "it to be off", |cx| approved(cx) == 0);
}

#[gpui_kit::test]
fn the_bases_of_the_worktrees_are_not_taken_away_before_the_answer(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let desk = desk(&shell, cx);
    let root = desk.repo.root.clone();
    desk.repo
        .write(".gitignore", "cache/\nsetup.log\n*.sqlite3\n");
    desk.repo.commit_all("ignore the base");
    puts(&root.join(FILE), "harbor");
    quitting_agent(&shell, &desk.repo.base, cx);
    let (_, copy) = starts(&desk, "usta/one", None, cx);
    let base = Base::Server {
        engine: ade_core::Engine::Postgres,
        service: "db".to_owned(),
        name: "harbor_dev".to_owned(),
        variables: vec!["DATABASE_URL".to_owned()],
    };
    let own = json!({ "base": base, "name": "harbor_dev_copy_1", "is_made": true });
    let record = json!({ "root": root, "branch": "usta/one", "bases": [own] });
    std::fs::write(format!("{}.base.json", copy.display()), record.to_string()).unwrap();
    desk.cockpit.update(cx, |cockpit, cx| {
        cockpit.gives_every_copy_a_base(desk.project, vec![base], cx);
    });
    let is_on = |cx: &mut VisualTestContext| {
        desk.cockpit.read_with(cx, |cockpit, _| {
            let setup = cockpit.setup(desk.project);
            setup.is_some_and(|setup| !setup.approved_bases.is_empty())
        })
    };
    wait_until(cx, "it to be on", |cx| is_on(cx));
    let view = shell.read_with(cx, |shell, _| shell.project().clone());
    desk.cockpit
        .update(cx, |cockpit, cx| cockpit.open_project(desk.project, cx));
    frame(cx);
    view.update(cx, |view, cx| view.show(ProjectTab::Worktrees, cx));
    wait_until(cx, "the switch to stand", |cx| {
        frame(cx);
        bounds(cx, ids::BASES_SWITCH).is_some()
    });
    for (answer, stays) in [(ids::QUESTION_CANCEL, true), (ids::QUESTION_ANSWER, false)] {
        pass(UNTIL_IT_STANDS, cx);
        let switch = bounds(cx, ids::BASES_SWITCH).unwrap();
        click_on(cx, switch.center());
        wait_until(cx, "the question", |cx| {
            frame(cx);
            bounds(cx, answer).is_some()
        });
        assert!(is_on(cx), "not before the answer");
        pass(UNTIL_IT_STANDS, cx);
        cx.update(|window, cx| window.click(answer, cx));
        match stays {
            true => {
                pass(UNTIL_IT_STANDS, cx);
                assert!(is_on(cx));
            }
            false => wait_until(cx, "it to be off", |cx| !is_on(cx)),
        }
    }
}
