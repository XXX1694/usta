use std::sync::Arc;
use std::time::Duration;

use ade_core::forge::{Outcome, Pr};
use ade_ui::cockpit::{PanelTab, SentNowhere};
use ade_ui::ids;
use gpui_kit::test::TestWindowExt;
use gpui_kit::{ElementId, TestAppContext, VisualTestContext};

use crate::support::forge::{ADDRESS, Server, followed, pr_42};
use crate::support::repo::{commit_all, git, write};
use crate::support::review::{Desk, desk};
use crate::support::settings::click;
use crate::support::wakeups::live_for;
use crate::support::{frame, open, wait_until};

const GONE: Duration = Duration::from_secs(1);

fn label(cx: &mut VisualTestContext, id: impl Into<ElementId>) -> Option<String> {
    let id = id.into();
    frame(cx);
    cx.update(|window, _| {
        let found = window.try_find(id)?;
        found.label().map(ToString::to_string)
    })
}

fn waits_for_it(desk: &Desk, cx: &mut VisualTestContext) {
    wait_until(cx, "the commit nobody else has", |cx| {
        let one = SentNowhere {
            base: "main".to_owned(),
            commits: 1,
        };
        desk.cockpit.read_with(cx, |cockpit, _| {
            cockpit.sent_nowhere(desk.project) == Some(&one)
        })
    });
}

#[gpui_kit::test]
fn home_names_the_commits_that_are_only_here_and_leads_to_them(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let desk = desk(&shell, cx);
    desk.repo.git(&["remote", "add", "origin", ADDRESS]);
    let there = "refs/remotes/origin/main";
    desk.repo.git(&["update-ref", there, "main"]);
    desk.repo.write("src/menu.js", "espresso: 1000\n");
    desk.repo.commit_all("My own prices");
    waits_for_it(&desk, cx);

    desk.cockpit.update(cx, |cockpit, cx| cockpit.show_home(cx));
    let line = ids::sent_nowhere(desk.project);
    assert_eq!(
        label(cx, line.clone()).as_deref(),
        Some("harbor: 1 commit in main is only on this Mac")
    );
    click(line.clone(), cx);
    desk.cockpit.read_with(cx, |cockpit, _| {
        assert_eq!(cockpit.shown_session(), Some(desk.session));
        assert!(cockpit.panel_shown());
        assert_eq!(cockpit.panel_tab(), PanelTab::Changes);
    });

    desk.repo.git(&["update-ref", there, "main"]);
    desk.cockpit.update(cx, |cockpit, cx| cockpit.show_home(cx));
    wait_until(cx, "the server to have it", |cx| {
        desk.cockpit.read_with(cx, |cockpit, _| {
            cockpit.sent_nowhere(desk.project).is_none()
        })
    });
    live_for(GONE, cx);
    assert_eq!(label(cx, line), None);
}

#[gpui_kit::test]
fn a_merge_says_what_is_left_open_and_takes_my_commits_along(cx: &mut TestAppContext) {
    let server: Arc<Server> = Server::saying(Pr {
        open_threads: 2,
        ..pr_42(&[("test", Outcome::Passed)])
    });
    let (desk, _shell, cx) = followed(cx, &server);
    let there = "refs/remotes/origin/main";
    desk.repo.git(&["update-ref", there, "main"]);
    let beside = desk.repo.base.join("beside");
    let place = beside.to_str().unwrap();
    desk.repo
        .git(&["worktree", "add", "--quiet", place, "main"]);
    write(&beside, "src/menu.js", "espresso: 1000\n");
    commit_all(&beside, "My own prices");
    git(&beside, &["checkout", "--quiet", "--detach"]);
    waits_for_it(&desk, cx);

    wait_until(cx, "the button of the merge", |cx| {
        label(cx, ids::CHANGES_PR).as_deref() == Some("Merge")
    });
    click(ids::CHANGES_PR, cx);
    assert_eq!(
        label(cx, ids::PR_STILL_OPEN).as_deref(),
        Some("2 comments are not resolved")
    );
    assert_eq!(
        label(cx, ids::PR_WITHOUT_MINE).as_deref(),
        Some("1 commit of yours in main is not in this PR")
    );
    click(ids::PR_ADD_MINE, cx);
    assert_eq!(label(cx, ids::PR_MERGE_ASKS), None);
    desk.wait_for(cx, "my commit to come along", |view| {
        view.snapshot.ahead > 0
    });
    assert!(desk.repo.root.join("src/menu.js").exists());
    assert!(
        server.heard("merge").is_empty(),
        "nothing went out by itself"
    );
    wait_until(cx, "the way to send it", |cx| {
        label(cx, ids::CHANGES_OPEN_PR).as_deref() == Some("Push to GitHub")
    });
}
