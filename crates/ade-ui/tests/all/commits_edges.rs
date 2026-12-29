use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use crate::support::history::{Told, history, id, settle, told, wait_for_commits};
use crate::support::keys::{bind, press};
use crate::support::pointer::bounds;
use crate::support::repo::{Repo, commit_all, git, write};
use crate::support::wakeups::{live_for, watch};
use crate::support::{feed, frame, open, wait_until};
use ade_core::{AgentStatus, BusEvent, SessionId, TaskSession};
use ade_ui::cockpit::PanelTab;
use ade_ui::{Shell, ids};
use gpui_kit::base::test_support::snapshots;
use gpui_kit::test::TestWindowExt;
use gpui_kit::{Entity, Modifiers, Role, TestAppContext, VisualTestContext, px, size};

fn desk(repo: Repo, cx: &mut TestAppContext) -> (Entity<Shell>, Told, &mut VisualTestContext) {
    let (shell, cx) = open(cx, None);
    cx.simulate_resize(size(px(1440.), px(900.)));
    let told = told(&shell, repo, cx);
    crate::support::history::show_commits(&shell, cx);
    (shell, told, cx)
}

fn slot(told: &Told, name: &str) -> PathBuf {
    let folder = told.repo.base.join(name);
    let branch = format!("usta/{name}");
    let place = folder.to_str().unwrap();
    git(
        &told.repo.root,
        &["worktree", "add", "--quiet", "-b", &branch, place],
    );
    write(&folder, "work.txt", name);
    commit_all(&folder, &format!("work in {name}"));
    folder
}

fn session_in(told: &Told, folder: PathBuf, status: AgentStatus) -> TaskSession {
    let mut session = told.session.clone();
    session.id = SessionId::new();
    session.project_root = folder;
    session.agent_status = status;
    session.created_at = ade_core::time::now();
    session
}

fn branches(shell: &Entity<Shell>, cx: &mut VisualTestContext) -> Vec<String> {
    let Some(read) = history(shell, cx) else {
        return Vec::new();
    };
    let names = (0..read.len()).flat_map(|at| read.names(at).to_vec());
    names.map(|name| name.text).collect()
}

#[gpui_kit::test]
fn the_agent_that_works_is_drawn_before_those_that_rest(cx: &mut TestAppContext) {
    let (shell, told, cx) = desk(Repo::new(), cx);
    let folders: Vec<PathBuf> = (1..=5)
        .map(|at| slot(&told, &format!("slot-{at}")))
        .collect();
    let events = folders.iter().enumerate().map(|(at, folder)| {
        let works = at == 4;
        let status = match works {
            true => AgentStatus::Working,
            false => AgentStatus::Idle,
        };
        let mut session = session_in(&told, folder.clone(), status);
        if works {
            session.created_at -= chrono::TimeDelta::hours(5);
        }
        BusEvent::Session(Arc::new(session))
    });
    feed(&shell, cx, events.collect());
    wait_until(cx, "the tree", |cx| {
        branches(&shell, cx).contains(&"usta/slot-5".to_owned())
    });
    let read = history(&shell, cx).unwrap();
    assert_eq!(read.folded(), 2, "{:?}", branches(&shell, cx));
}

#[gpui_kit::test]
fn a_branch_without_a_commit_still_leads_to_the_history(cx: &mut TestAppContext) {
    let repo = Repo::new();
    repo.git(&["switch", "--quiet", "--orphan", "pages"]);
    let (shell, _told, cx) = desk(repo, cx);
    let read = wait_for_commits(&shell, 1, cx);
    frame(cx);
    assert!(bounds(cx, ids::commit(id(&read, 0))).is_some());
    assert!(bounds(cx, ids::COMMITS_EMPTY).is_none());
    let here = cx.update(|window, _| {
        let row = window.find(ids::COMMITS_HERE);
        row.label().unwrap_or_default().to_owned()
    });
    assert_eq!(here, "pages");
}

#[gpui_kit::test]
fn a_branch_made_in_the_tree_is_seen_there(cx: &mut TestAppContext) {
    let repo = Repo::new();
    repo.write("a.txt", "x\n");
    repo.commit_all("second");
    let (shell, _told, cx) = desk(repo, cx);
    bind(&shell, cx);
    let read = wait_for_commits(&shell, 2, cx);
    frame(cx);
    let first = id(&read, 1);
    cx.update(|window, cx| window.click(ids::commit(first), cx));
    wait_until(cx, "the page of the commit", |cx| {
        bounds(cx, ids::COMMIT_BRANCH).is_some()
    });
    settle(cx);
    assert!(bounds(cx, ids::commit_names(first)).is_none());
    cx.update(|window, cx| window.click(ids::COMMIT_BRANCH, cx));
    frame(cx);
    cx.simulate_input("try");
    press(cx, "enter");
    wait_until(cx, "the new branch", |cx| {
        branches(&shell, cx).contains(&"try".to_owned())
    });
    settle(cx);
    assert!(bounds(cx, ids::commit_names(first)).is_some());
    assert_eq!(history(&shell, cx).unwrap().folded(), 0);
}

#[gpui_kit::test]
fn a_repository_that_cannot_be_read_is_not_asked_all_the_time(cx: &mut TestAppContext) {
    let repo = Repo::new();
    let config = repo.root.join(".git/config");
    std::fs::write(&config, "[core\nbroken").unwrap();
    let (shell, _told, cx) = desk(repo, cx);
    live_for(Duration::from_secs(1), cx);
    let heard = watch(&shell, cx);
    live_for(Duration::from_secs(12), cx);
    assert_eq!(heard.count(), 0);
}

#[gpui_kit::test]
fn a_screen_reader_hears_the_row_under_the_ring(cx: &mut TestAppContext) {
    let repo = Repo::new();
    repo.write("a.txt", "x\n");
    repo.commit_all("second");
    let (shell, _told, cx) = desk(repo, cx);
    bind(&shell, cx);
    wait_for_commits(&shell, 2, cx);
    let (cockpit, trees) = shell.read_with(cx, |shell, _| {
        (shell.cockpit().clone(), shell.trees().clone())
    });
    cx.update(|window, cx| trees.show(PanelTab::Commits, &cockpit, window, cx));
    frame(cx);
    let rows = |cx: &mut VisualTestContext| -> Vec<(String, Option<bool>)> {
        cx.update(|window, _| {
            let list = gpui_kit::ElementId::from(ids::COMMITS_KEYS);
            let mut found = snapshots(window);
            found.retain(|found| found.role() == Some(Role::ListItem));
            found.retain(|found| found.path().contains(&list));
            found.sort_by(|one, other| {
                f32::from(one.bounds().top()).total_cmp(&f32::from(other.bounds().top()))
            });
            found
                .into_iter()
                .map(|found| {
                    (
                        found.label().unwrap_or_default().to_owned(),
                        found.selected(),
                    )
                })
                .collect()
        })
    };
    let said = rows(cx);
    assert_eq!(
        said.len(),
        2,
        "the rows belong to the list that has the keyboard"
    );
    assert!(said[0].0.starts_with("second, "), "{said:?}");
    assert!(said[1].0.starts_with("initial, "), "{said:?}");
    assert_eq!((said[0].1, said[1].1), (Some(true), Some(false)));
    press(cx, "down");
    let said = rows(cx);
    assert_eq!((said[0].1, said[1].1), (Some(false), Some(true)));
}

#[gpui_kit::test]
fn my_branch_says_in_words_what_the_server_has(cx: &mut TestAppContext) {
    let (shell, told, cx) = desk(Repo::new(), cx);
    wait_for_commits(&shell, 1, cx);
    frame(cx);
    let says = |cx: &mut VisualTestContext| {
        cx.update(|window, _| {
            let row = window.try_find(ids::COMMITS_HERE);
            row.and_then(|row| row.label().map(str::to_owned))
        })
    };
    let alone = says(cx).unwrap();
    assert_eq!(alone, "main", "without a server there is nothing to say");
    let server = told.repo.base.join("server.git");
    let there = server.to_str().unwrap();
    git(&told.repo.base, &["init", "--quiet", "--bare", there]);
    told.repo.git(&["remote", "add", "origin", there]);
    told.repo.git(&["push", "--quiet", "origin", "main"]);
    wait_until(cx, "it is there", |cx| {
        says(cx).as_deref() == Some("main, on the server")
    });
    told.repo.git(&["checkout", "--quiet", "-b", "mine"]);
    told.repo.write("mine.txt", "mine\n");
    told.repo.commit_all("mine");
    wait_until(cx, "it is not there", |cx| {
        says(cx).as_deref() == Some("mine, not on the server")
    });
    let served = |cx: &mut VisualTestContext| bounds(cx, ids::COMMITS_SERVED).is_some();
    wait_until(cx, "the line says where the server begins", served);
    told.repo.git(&["push", "--quiet", "origin", "mine"]);
    wait_until(cx, "all of it is there", |cx| {
        says(cx).as_deref() == Some("mine, on the server") && !served(cx)
    });
}

#[gpui_kit::test]
fn a_branch_says_where_it_is_open_under_the_pointer(cx: &mut TestAppContext) {
    let (shell, told, cx) = desk(Repo::new(), cx);
    slot(&told, "slot-3");
    let read = wait_for_commits(&shell, 2, cx);
    settle(cx);
    let (row, place) = (id(&read, 0), ids::commit_place(id(&read, 0)));
    let is_seen =
        |cx: &mut VisualTestContext| cx.update(|window, _| window.find(place.clone()).visible());
    assert!(!is_seen(cx), "at rest it is quiet");
    let middle = bounds(cx, ids::commit(row)).unwrap().center();
    cx.simulate_mouse_move(middle, None, Modifiers::none());
    frame(cx);
    assert!(is_seen(cx));
    let said = cx.update(|window, _| {
        let row = window.find(ids::commit(row));
        row.label().map(str::to_owned)
    });
    assert!(said.unwrap().contains("usta/slot-3, "), "and its folder");
}
