use std::time::Duration;

use ade_core::forge::{Author, Issue, IssueId, IssueLink, Outcome, Pr, PrState, Repo, Standing};
use ade_core::time;
use ade_forge::Body;
use ade_ui::ids;
use gpui_kit::test::TestWindowExt;
use gpui_kit::{TestAppContext, VisualTestContext};

use crate::support::forge::{ADDRESS, Server, followed, pr_42};
use crate::support::{frame, wait_until};

fn issue_12() -> (Issue, Body) {
    let issue = Issue {
        number: 12,
        title: "Percent field accepts 120".to_owned(),
        url: None,
        labels: Vec::new(),
        author: Author {
            login: "maria".to_owned(),
            standing: Standing::Insider,
        },
        is_open: true,
        changed_at: time::now(),
    };
    (issue, Body::default())
}

fn under(cx: &mut VisualTestContext) -> Option<String> {
    frame(cx);
    cx.update(|window, _| {
        let line = window.try_find(ids::CHANGES_PR_UNDER)?;
        line.label().map(ToOwned::to_owned)
    })
}

#[gpui_kit::test]
fn an_issue_that_stayed_open_after_the_merge_is_told_and_closed(cx: &mut TestAppContext) {
    let server = Server::saying(pr_42(&[("test", Outcome::Passed)]));
    *server.issues.lock().unwrap() = vec![issue_12()];
    let (desk, _shell, cx) = followed(cx, &server);
    let repo = Repo::at(ADDRESS);
    let link = IssueLink {
        id: IssueId::named("#12", repo.as_ref()).unwrap(),
        title: "Percent field accepts 120".to_owned(),
        closed_at: None,
        told_at: None,
    };
    desk.cockpit.update(cx, |cockpit, cx| {
        cockpit.links_an_issue(desk.session, link, cx);
    });
    server.says(Ok(Pr {
        state: PrState::Merged,
        head: desk.repo.git(&["rev-parse", "HEAD"]),
        ..pr_42(&[("test", Outcome::Passed)])
    }));
    desk.cockpit
        .update(cx, |cockpit, _| cockpit.look_at_the_pr_again(desk.session));
    wait_until(cx, "the issue to be looked at", |cx| {
        cx.executor().advance_clock(Duration::from_secs(11));
        desk.cockpit
            .read_with(cx, |cockpit, _| cockpit.issue_is_still_open(desk.session))
    });
    assert_eq!(under(cx).as_deref(), Some("Issue 12 is still open"));

    desk.cockpit
        .update(cx, |cockpit, cx| cockpit.close_the_issue(desk.session, cx));
    wait_until(cx, "the issue to be closed", |cx| {
        under(cx).as_deref() == Some("Issue 12 is closed")
    });
    assert_eq!(server.heard("close"), ["close 12"]);
}
