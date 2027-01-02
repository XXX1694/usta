use std::path::Path;

use ade_core::forge::{Outcome, Pr, PrState};
use ade_core::{AgentStatus, BusEvent, SessionId, TaskSession};
use ade_ui::cockpit::GitView;
use ade_ui::{ids, prefs};
use gpui_kit::{TestAppContext, VisualTestContext, px, size};

use crate::bar::git as view_of;
use crate::home_overview::{SETTLED, home, said_in};
use crate::support::forge::{Server, followed, pr_42};
use crate::support::pointer::bounds;
use crate::support::repo::{commit_all, git, write};
use crate::support::wakeups::{nudge, pass};
use crate::support::yard::desk;
use crate::support::{cockpit, feed, open, project, session, wait_until};

const ROOT: &str = "/work/alone";
const SAYS_IT: usize = 20;

fn stands(view: GitView, head: &str, unmerged: u32) -> GitView {
    let mut view = view;
    view.files.clear();
    view.snapshot.head = Some(head.to_owned());
    view.unmerged = unmerged;
    view
}

fn says(cx: &mut VisualTestContext, session: SessionId) -> Option<String> {
    let row = ids::branch_on_home(session);
    bounds(cx, row.clone())?;
    said_in(cx, row).pop()
}

type Turn = (&'static str, u32, bool);

fn told_in_turn(cx: &mut TestAppContext, turns: &[Turn]) -> Vec<(Option<String>, bool)> {
    let harbor = project("harbor_app");
    let mut works = session(&harbor, "Uneven splits", AgentStatus::Working);
    works.project_root = ROOT.into();
    let (shell, cx) = home(&[&works], cx);
    let cockpit = cockpit(&shell, cx);
    let mut told = Vec::new();
    for (head, unmerged, is_counted) in turns {
        let view = GitView {
            is_counted: *is_counted,
            ..stands(view_of(Path::new(ROOT), 0, 0), head, *unmerged)
        };
        cockpit.update(cx, |cockpit, cx| cockpit.show_git(ROOT.into(), view, cx));
        pass(SAYS_IT, cx);
        let said = says(cx, works.id);
        pass(SETTLED, cx);
        told.push((said, says(cx, works.id).is_some()));
    }
    told
}

fn stays() -> (Option<String>, bool) {
    (Some("Working".to_owned()), true)
}

fn goes() -> (Option<String>, bool) {
    (Some("Merged".to_owned()), false)
}

#[gpui_kit::test]
fn a_fresh_branch_that_takes_a_newer_base_was_not_merged(cx: &mut TestAppContext) {
    let told = told_in_turn(cx, &[("aaaaaaa", 0, true), ("bbbbbbb", 0, true)]);
    assert_eq!(told, [stays(), stays()], "it has no commit of its own");
}

#[gpui_kit::test]
fn a_branch_whose_commits_were_thrown_away_was_not_merged(cx: &mut TestAppContext) {
    let told = told_in_turn(cx, &[("aaaaaaa", 2, true), ("bbbbbbb", 0, true)]);
    assert_eq!(told, [stays(), stays()]);
}

#[gpui_kit::test]
fn commits_that_could_not_be_counted_are_not_called_merged(cx: &mut TestAppContext) {
    let turns = [
        ("aaaaaaa", 2, true),
        ("aaaaaaa", 0, false),
        ("aaaaaaa", 0, true),
    ];
    assert_eq!(told_in_turn(cx, &turns), [stays(), stays(), goes()]);
}

#[gpui_kit::test]
fn another_branch_in_the_same_folder_is_not_called_merged_while_it_is_not_counted(
    cx: &mut TestAppContext,
) {
    let harbor = project("harbor_app");
    let mut works = session(&harbor, "Uneven splits", AgentStatus::Working);
    works.project_root = ROOT.into();
    let (shell, cx) = home(&[&works], cx);
    let cockpit = cockpit(&shell, cx);
    let turns = [
        ("feature/a", 2, true),
        ("feature/a", 0, true),
        ("feature/b", 0, false),
    ];
    let told = turns.map(|(branch, unmerged, is_counted)| {
        let mut view = stands(view_of(Path::new(ROOT), 0, 0), "aaaaaaa", unmerged);
        view.is_counted = is_counted;
        view.snapshot.branch = Some(branch.to_owned());
        cockpit.update(cx, |cockpit, cx| cockpit.show_git(ROOT.into(), view, cx));
        pass(SETTLED, cx);
        says(cx, works.id).is_some()
    });
    assert_eq!(told, [true, false, true]);
}

#[gpui_kit::test]
fn a_branch_whose_own_commits_are_all_in_its_base_says_so_and_goes(cx: &mut TestAppContext) {
    let turns = [
        ("aaaaaaa", 2, true),
        ("aaaaaaa", 0, true),
        ("bbbbbbb", 1, true),
    ];
    let told = told_in_turn(cx, &turns);
    assert_eq!(told, [stays(), goes(), stays()], "new work brings it back");
}

#[gpui_kit::test]
fn a_merge_by_usta_takes_the_branch_out_and_a_newer_base_does_not(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    cx.simulate_resize(size(px(1440.), px(900.)));
    let desk = desk(&shell, cx);
    assert!(desk.start("usta/first", cx));
    let (first, slot) = desk.started(None, cx);
    desk.cockpit.update(cx, |cockpit, cx| cockpit.show_home(cx));
    let is_there = |cx: &mut VisualTestContext| {
        pass(SETTLED, cx);
        says(cx, first).is_some()
    };
    wait_until(cx, "the branch in the overview", |cx| is_there(cx));

    desk.repo.write("src/other.txt", "another task\n");
    desk.repo.commit_all("another task");
    let newer = desk.repo.git(&["rev-parse", "HEAD"]);
    git(&slot, &["merge", "--quiet", "--ff-only", "main"]);
    wait_until(cx, "the newer base to be seen", |cx| {
        desk.cockpit.read_with(cx, |cockpit, _| {
            let session = cockpit.state().session(first).unwrap();
            let head = cockpit
                .git_of(session)
                .and_then(|it| it.snapshot.head.clone());
            head.is_some_and(|head| newer.starts_with(&head))
        })
    });
    assert!(is_there(cx), "nobody merged it");

    write(&slot, "src/app.txt", "app, improved\n");
    commit_all(&slot, "improve the app");
    wait_until(cx, "the worktree to be ready to merge", |cx| {
        desk.cockpit
            .read_with(cx, |cockpit, _| cockpit.can_merge_slot(first))
    });
    assert!(is_there(cx));
    desk.cockpit
        .update(cx, |cockpit, cx| assert!(cockpit.merge_slot(first, cx)));
    wait_until(cx, "the merged branch to go", |cx| !is_there(cx));
}

#[gpui_kit::test]
fn a_merged_pull_request_takes_its_branch_out(cx: &mut TestAppContext) {
    let server = Server::saying(pr_42(&[("test", Outcome::Passed)]));
    let (desk, _shell, cx) = followed(cx, &server);
    cx.simulate_resize(size(px(1440.), px(900.)));
    desk.cockpit.update(cx, |cockpit, cx| cockpit.show_home(cx));
    let is_there = |cx: &mut VisualTestContext| {
        pass(SETTLED, cx);
        says(cx, desk.session).is_some()
    };
    wait_until(cx, "the branch in the overview", |cx| is_there(cx));
    server.says(Ok(Pr {
        state: PrState::Merged,
        head: desk.repo.git(&["rev-parse", "HEAD"]),
        ..pr_42(&[("test", Outcome::Passed)])
    }));
    desk.cockpit
        .update(cx, |cockpit, _| cockpit.look_at_the_pr_again(desk.session));
    wait_until(cx, "the merged branch to go", |cx| !is_there(cx));
}

fn two_branches(harbor: &ade_core::Project) -> [TaskSession; 2] {
    ["one", "two"].map(|name| {
        let mut ready = session(harbor, name, AgentStatus::ReadyForReview);
        ready.branch = Some(format!("feature/{name}"));
        ready
    })
}

#[gpui_kit::test]
fn a_branch_that_goes_folds_and_the_next_one_glides_up(cx: &mut TestAppContext) {
    let harbor = project("harbor_app");
    let [one, two] = two_branches(&harbor);
    let (shell, cx) = home(&[&one, &two], cx);
    let top = |cx: &mut VisualTestContext, of: &TaskSession| {
        bounds(cx, ids::branch_on_home(of.id)).map(|row| row.top())
    };
    let (first, second) = (top(cx, &one).unwrap(), top(cx, &two).unwrap());
    let (goes, stays) = if first < second {
        (&one, &two)
    } else {
        (&two, &one)
    };
    let (up, down) = (first.min(second), first.max(second));
    feed(&shell, cx, vec![BusEvent::SessionDeleted(goes.id)]);
    pass(4, cx);
    let between = top(cx, stays).unwrap();
    assert!(up < between && between < down, "{up} {between} {down}");
    pass(SETTLED, cx);
    assert_eq!((top(cx, goes), top(cx, stays)), (None, Some(up)));
    assert_eq!(nudge(cx), 0, "it asks for no more frames");
}

#[gpui_kit::test]
fn with_reduce_motion_a_branch_that_goes_is_gone_at_once(cx: &mut TestAppContext) {
    let harbor = project("harbor_app");
    let [one, two] = two_branches(&harbor);
    let (shell, cx) = home(&[&one, &two], cx);
    cx.update(|_, cx| prefs::change(cx, |prefs| prefs.reduce_motion = Some(true)));
    pass(1, cx);
    feed(&shell, cx, vec![BusEvent::SessionDeleted(one.id)]);
    pass(1, cx);
    assert_eq!(bounds(cx, ids::branch_on_home(one.id)), None);
    assert!(bounds(cx, ids::branch_on_home(two.id)).is_some());
}
