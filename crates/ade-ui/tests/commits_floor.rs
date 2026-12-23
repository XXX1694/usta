#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::path::PathBuf;
use std::sync::Arc;

use ade_core::{AgentStatus, BusEvent, TaskSession};
use ade_ui::shortcuts::ToggleCommits;
use ade_ui::{Shell, ids, layout_memory};
use gpui_kit::test::TestWindowExt;
use gpui_kit::{
    Bounds, Entity, Modifiers, MouseButton, Pixels, ScrollDelta, ScrollEvent, TestAppContext,
    VisualTestContext, point, px, size,
};
use support::history::{Told, history, id, settle, show_commits, told, wait_for_commits};
use support::keys::{bind, has_focus};
use support::pointer::bounds;
use support::repo::{Repo, commit_all, git, write};
use support::{feed, frame, open, open_session, wait_until};

const LEAST: Pixels = px(160.);

fn desk(cx: &mut TestAppContext) -> (Entity<Shell>, Told, &mut VisualTestContext) {
    let (shell, cx) = open(cx, None);
    cx.simulate_resize(size(px(1440.), px(900.)));
    let told = told(&shell, Repo::new(), cx);
    show_commits(&shell, cx);
    wait_for_commits(&shell, 1, cx);
    (shell, told, cx)
}

fn slot(told: &Told, name: &str) -> PathBuf {
    let folder = told.repo.base.join(name);
    let place = folder.to_str().unwrap();
    let branch = format!("usta/{name}");
    let add = ["worktree", "add", "--quiet", "-b", &branch, place];
    git(&told.repo.root, &add);
    folder
}

fn work_in(
    shell: &Entity<Shell>,
    told: &Told,
    folder: PathBuf,
    cx: &mut VisualTestContext,
) -> TaskSession {
    let mut session = told.session.clone();
    session.id = ade_core::SessionId::new();
    session.project_root = folder;
    session.agent_status = AgentStatus::Working;
    feed(
        shell,
        cx,
        vec![BusEvent::Session(Arc::new(session.clone()))],
    );
    session
}

fn place(cx: &mut VisualTestContext, id: &'static str) -> Bounds<Pixels> {
    bounds(cx, id).unwrap_or_else(|| panic!("{id} is not in the window"))
}

fn scroll(cx: &mut VisualTestContext, by: Pixels) {
    let position = place(cx, ids::COMMITS_SCROLL).center();
    cx.simulate_event(ScrollEvent {
        position,
        delta: ScrollDelta::Pixels(point(px(0.), -by)),
        ..ScrollEvent::default()
    });
    frame(cx);
}

fn said(cx: &mut VisualTestContext, id: &'static str) -> String {
    cx.update(|window, _| window.find(id).label().unwrap_or_default().to_owned())
}

#[gpui_kit::test]
fn where_i_am_never_scrolls_away_and_leads_back(cx: &mut TestAppContext) {
    let (shell, told, cx) = desk(cx);
    for number in 0..40 {
        told.repo.write("a.txt", &format!("{number}\n"));
        told.repo.commit_all(&format!("step {number}"));
    }
    let read = wait_for_commits(&shell, 41, cx);
    let tip = ids::commit(id(&read, 0));
    let (head, row) = (place(cx, ids::COMMITS_FOLD), place(cx, ids::COMMITS_HERE));
    assert_eq!(row.size.height, px(28.));
    assert!(row.top() >= head.bottom() && row.top() < head.bottom() + px(6.));
    scroll(cx, px(700.));
    assert!(
        bounds(cx, tip.clone()).is_none(),
        "the newest is out of sight"
    );
    assert_eq!(place(cx, ids::COMMITS_HERE), row, "and the row stays");
    cx.update(|window, cx| window.click(ids::COMMITS_HERE, cx));
    frame(cx);
    let back = bounds(cx, tip).unwrap();
    assert!(back.top() >= row.bottom() - px(1.), "a click leads to it");
}

#[gpui_kit::test]
fn i_am_on_the_branch_of_the_open_session(cx: &mut TestAppContext) {
    let (shell, told, cx) = desk(cx);
    let here = |cx: &mut VisualTestContext| {
        let read = history(&shell, cx).unwrap();
        (read.branch().unwrap().to_owned(), read.head())
    };
    assert_eq!(here(cx).0, "main", "no session is open");
    let folder = slot(&told, "login");
    write(&folder, "login.txt", "x\n");
    commit_all(&folder, "sign in");
    let session = work_in(&shell, &told, folder, cx);
    wait_for_commits(&shell, 2, cx);
    open_session(&shell, cx, session.id);
    wait_until(cx, "the branch of the open session", |cx| {
        here(cx).0 == "usta/login"
    });
    let read = history(&shell, cx).unwrap();
    assert_eq!(
        read.head(),
        Some(id(&read, 0)),
        "the ring is on its newest commit"
    );
    assert_eq!(read.lane(0), 0);
    assert_eq!(said(cx, ids::COMMITS_HERE), "usta/login");
    told.cockpit.update(cx, |cockpit, cx| cockpit.show_home(cx));
    wait_until(cx, "the branch of the folder again", |cx| {
        here(cx).0 == "main"
    });
}

#[gpui_kit::test]
fn arrows_stand_beside_the_branch_and_move_to_the_head_when_folded(cx: &mut TestAppContext) {
    let (shell, told, cx) = desk(cx);
    let arrows = || ids::branch_distance("main");
    let server = told.repo.base.join("server.git");
    let there = server.to_str().unwrap();
    git(&told.repo.base, &["init", "--quiet", "--bare", there]);
    git(&told.repo.root, &["remote", "add", "origin", there]);
    git(&told.repo.root, &["push", "--quiet", "origin", "main"]);
    told.repo.write("a.txt", "x\n");
    told.repo.commit_all("not pushed");
    wait_for_commits(&shell, 2, cx);
    wait_until(cx, "the arrow", |cx| bounds(cx, arrows()).is_some());
    assert!(bounds(cx, ids::COMMITS_DISTANCE).is_none(), "said once");
    cx.update(|window, cx| window.click(ids::COMMITS_FOLD, cx));
    frame(cx);
    assert!(bounds(cx, ids::COMMITS_HERE).is_none());
    assert!(
        bounds(cx, ids::COMMITS_DISTANCE).is_some(),
        "the folded head says it"
    );
}

#[gpui_kit::test]
fn one_row_unfolds_the_other_branches_and_folds_them(cx: &mut TestAppContext) {
    let (shell, told, cx) = desk(cx);
    assert!(bounds(cx, ids::COMMITS_MORE).is_none(), "nothing is folded");
    let folder = slot(&told, "side");
    for number in 0..6 {
        git(
            &folder,
            &[
                "checkout",
                "--quiet",
                "-b",
                &format!("side-{number}"),
                "main",
            ],
        );
        write(&folder, "side.txt", &format!("{number}\n"));
        commit_all(&folder, &format!("side {number}"));
    }
    let few = wait_for_commits(&shell, 4, cx);
    assert_eq!(few.folded(), 4, "side-0 to side-2 and the empty usta/side");
    assert!(few.width() <= 4);
    assert_eq!(said(cx, ids::COMMITS_MORE), "4 more branches");
    let more = place(cx, ids::COMMITS_MORE);
    assert!(more.bottom() <= place(cx, ids::COMMITS_FLOOR).bottom());
    cx.update(|window, cx| window.click(ids::COMMITS_MORE, cx));
    let every = wait_for_commits(&shell, 7, cx);
    assert!(every.shows_every_branch());
    cx.update(|window, cx| window.click(ids::COMMITS_MORE, cx));
    wait_for_commits(&shell, 4, cx);
}

#[gpui_kit::test]
fn sessions_get_their_room_first_and_the_tree_the_rest(cx: &mut TestAppContext) {
    let (shell, told, cx) = desk(cx);
    let floor = |cx: &mut VisualTestContext| place(cx, ids::COMMITS_FLOOR);
    let roomy = floor(cx);
    let list = place(cx, ids::SIDEBAR_GROUPS);
    assert!(roomy.size.height > px(400.), "{roomy:?}");
    assert!((roomy.top() - list.bottom()).abs() <= px(1.));
    cx.simulate_resize(size(px(880.), px(640.)));
    frame(cx);
    told.cockpit
        .update(cx, |cockpit, cx| cockpit.show_sidebar(cx));
    frame(cx);
    assert!(floor(cx).size.height <= px(256.), "{:?}", floor(cx));
    let below = place(cx, ids::SIDEBAR_SETTINGS).top() - floor(cx).bottom();
    assert!(below <= px(9.), "no gap under it: {below}");
    cx.simulate_resize(size(px(1440.), px(900.)));
    let more = (0..30).map(|number| {
        let mut session = told.session.clone();
        session.id = ade_core::SessionId::new();
        session.title = format!("More work {number}");
        BusEvent::Session(Arc::new(session))
    });
    feed(&shell, cx, more.collect());
    frame(cx);
    assert_eq!(floor(cx).size.height, LEAST, "the list needs the room");
}

#[gpui_kit::test]
fn the_border_is_dragged_kept_and_put_back(cx: &mut TestAppContext) {
    let (shell, _told, cx) = desk(cx);
    let floor = |cx: &mut VisualTestContext| place(cx, ids::COMMITS_FLOOR).size.height;
    let usual = floor(cx);
    let kept = |cx: &mut VisualTestContext| cx.update(|_, cx| layout_memory::current(cx));
    assert!(!kept(cx).commits_hidden);
    assert_eq!(kept(cx).commits_height, None);
    let border = place(cx, ids::COMMITS_BORDER).center();
    let to = border + point(px(0.), px(200.));
    cx.simulate_mouse_move(border, None, Modifiers::default());
    cx.simulate_mouse_down(border, MouseButton::Left, Modifiers::default());
    cx.simulate_mouse_move(
        border + point(px(0.), px(8.)),
        MouseButton::Left,
        Modifiers::default(),
    );
    cx.simulate_mouse_move(to, MouseButton::Left, Modifiers::default());
    cx.simulate_mouse_up(to, MouseButton::Left, Modifiers::default());
    frame(cx);
    let dragged = floor(cx);
    assert!(
        (dragged - (usual - px(200.))).abs() < px(3.),
        "{usual} {dragged}"
    );
    assert_eq!(kept(cx).commits_height.map(px), Some(dragged));

    let sidebar = shell.read_with(cx, |shell, _| shell.sidebar().clone());
    sidebar.update(cx, |sidebar, cx| {
        sidebar.restore_commits(true, None, cx);
        sidebar.restore_commits(false, Some(px(300.)), cx);
    });
    frame(cx);
    assert_eq!(floor(cx), px(300.), "a restart puts it back");

    let border = place(cx, ids::COMMITS_BORDER).center();
    cx.simulate_event(gpui_kit::MouseDownEvent {
        position: border,
        button: MouseButton::Left,
        click_count: 2,
        ..gpui_kit::MouseDownEvent::default()
    });
    cx.simulate_event(gpui_kit::MouseUpEvent {
        position: border,
        button: MouseButton::Left,
        click_count: 2,
        ..gpui_kit::MouseUpEvent::default()
    });
    frame(cx);
    assert_eq!(floor(cx), usual, "a double click gives the usual height");
}

#[gpui_kit::test]
fn the_palette_shows_the_tree_and_hides_it(cx: &mut TestAppContext) {
    let (shell, told, cx) = desk(cx);
    bind(&shell, cx);
    let toggle = |cx: &mut VisualTestContext| {
        cx.update(|window, cx| window.dispatch_action(Box::new(ToggleCommits), cx));
        frame(cx);
    };
    toggle(cx);
    assert!(bounds(cx, ids::COMMITS_FLOOR).is_none());
    told.cockpit
        .update(cx, |cockpit, cx| cockpit.toggle_sidebar(cx));
    frame(cx);
    toggle(cx);
    assert!(
        bounds(cx, ids::COMMITS_FLOOR).is_some(),
        "it brings the sidebar with it"
    );
    assert!(has_focus(cx, ids::COMMITS_KEYS));
}

#[gpui_kit::test]
fn a_rebase_while_the_tree_is_open_is_drawn_as_it_is(cx: &mut TestAppContext) {
    let (shell, told, cx) = desk(cx);
    let folder = slot(&told, "login");
    for (file, subject) in [("one.txt", "first try"), ("two.txt", "second try")] {
        write(&folder, file, "x\n");
        commit_all(&folder, subject);
    }
    told.repo.write("main.txt", "x\n");
    told.repo.commit_all("main went on");
    let session = work_in(&shell, &told, folder.clone(), cx);
    open_session(&shell, cx, session.id);
    wait_until(cx, "the line of the session", |cx| {
        history(&shell, cx)
            .is_some_and(|read| read.len() == 4 && read.branch() == Some("usta/login"))
    });
    let before = history(&shell, cx).unwrap();
    assert_eq!(before.width(), 2);
    let old = before.head().unwrap();
    git(&folder, &["rebase", "--quiet", "main"]);
    wait_until(cx, "the rebased branch", |cx| {
        history(&shell, cx).is_some_and(|read| read.head() != Some(old) && read.len() == 4)
    });
    settle(cx);
    let after = history(&shell, cx).unwrap();
    assert_eq!(after.width(), 1, "one line again");
    assert!(after.place_of(old).is_none());
    assert!(bounds(cx, ids::commit(old)).is_none());
    assert!(bounds(cx, ids::commit(after.head().unwrap())).is_some());
}

#[gpui_kit::test]
fn a_name_that_goes_up_to_the_new_commit_moves_no_row_at_once(cx: &mut TestAppContext) {
    let (shell, told, cx) = desk(cx);
    let folder = slot(&told, "login");
    work_in(&shell, &told, folder.clone(), cx);
    write(&folder, "one.txt", "x\n");
    commit_all(&folder, "first");
    let before = wait_for_commits(&shell, 2, cx);
    settle(cx);
    let (tip, main) = (ids::commit(id(&before, 0)), ids::commit(id(&before, 1)));
    let rested = bounds(cx, main.clone()).unwrap();
    assert_eq!(
        bounds(cx, tip).unwrap().size.height,
        px(46.),
        "it has a name"
    );
    write(&folder, "two.txt", "x\n");
    commit_all(&folder, "second");
    wait_for_commits(&shell, 3, cx);
    let started = bounds(cx, main.clone()).unwrap();
    assert!(
        (started.top() - rested.top()).abs() < px(1.),
        "{started:?} {rested:?}"
    );
    settle(cx);
    assert_eq!(bounds(cx, main).unwrap().top(), rested.top() + px(28.));
}

fn is_open(cx: &mut VisualTestContext) -> bool {
    bounds(cx, ids::COMMITS_FLOOR).is_some()
}

#[gpui_kit::test]
fn the_tree_is_open_by_itself_until_somebody_folds_it(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    cx.simulate_resize(size(px(1440.), px(900.)));
    assert!(
        bounds(cx, ids::COMMITS_FOLD).is_none(),
        "no project, no line"
    );
    let _told = told(&shell, Repo::new(), cx);
    wait_until(cx, "the tree", is_open);
    let hidden =
        |cx: &mut VisualTestContext| cx.update(|_, cx| layout_memory::current(cx).commits_hidden);
    assert!(!hidden(cx));
    cx.update(|window, cx| window.click(ids::COMMITS_FOLD, cx));
    frame(cx);
    assert!(!is_open(cx) && hidden(cx), "folded by hand");
    let other = Repo::new();
    let atlas = ade_core::Project::new("atlas", &other.root);
    feed(&shell, cx, vec![BusEvent::Project(Arc::new(atlas.clone()))]);
    let cockpit = support::cockpit(&shell, cx);
    cockpit.update(cx, |cockpit, cx| cockpit.open_project(atlas.id, cx));
    frame(cx);
    assert!(!is_open(cx), "in every project");
    cx.update(|window, cx| window.click(ids::COMMITS_FOLD, cx));
    frame(cx);
    assert!(is_open(cx) && !hidden(cx));
}

#[gpui_kit::test]
fn a_folder_without_commits_is_one_line_until_the_first_one(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    cx.simulate_resize(size(px(1440.), px(900.)));
    let repo = Repo::new();
    std::fs::remove_dir_all(repo.root.join(".git")).unwrap();
    let told = told(&shell, repo, cx);
    let chronicle = shell.read_with(cx, |shell, _| shell.chronicle().clone());
    wait_until(cx, "the folder to be looked at", |cx| {
        chronicle.read_with(cx, |chronicle, _| chronicle.is_known())
    });
    frame(cx);
    assert!(bounds(cx, ids::COMMITS_FOLD).is_some() && !is_open(cx));
    git(&told.repo.root, &["init", "--quiet", "-b", "main"]);
    for _ in 0..5 {
        std::thread::sleep(std::time::Duration::from_millis(100));
        frame(cx);
    }
    assert!(!is_open(cx), "a repository without a commit");
    told.repo.commit_all("first");
    wait_until(cx, "the tree by itself", is_open);
}

#[gpui_kit::test]
fn a_folded_line_opens_also_where_there_is_nothing_yet(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    cx.simulate_resize(size(px(1440.), px(900.)));
    let repo = Repo::new();
    std::fs::remove_dir_all(repo.root.join(".git")).unwrap();
    let _told = told(&shell, repo, cx);
    wait_until(cx, "the folded line", |cx| {
        bounds(cx, ids::COMMITS_FOLD).is_some()
    });
    cx.update(|window, cx| window.click(ids::COMMITS_FOLD, cx));
    wait_until(cx, "the offer to set up git", |cx| {
        bounds(cx, ids::COMMITS_SET_UP_GIT).is_some()
    });
    cx.update(|window, cx| window.click(ids::COMMITS_FOLD, cx));
    frame(cx);
    assert!(!is_open(cx));
    let kept = cx.update(|_, cx| layout_memory::current(cx));
    assert!(!kept.commits_hidden, "it was about this folder only");
}
