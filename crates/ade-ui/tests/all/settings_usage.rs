use ade_core::{AgentStatus, Spent};
use ade_ui::ids;
use gpui_kit::TestAppContext;
use gpui_kit::test::TestWindowExt;

use crate::support::kept::{kept, open};
use crate::support::{cockpit, frame, session, wait_until};

#[gpui_kit::test]
fn the_page_of_spending_names_the_project_the_model_and_the_session(cx: &mut TestAppContext) {
    let kept = kept(0);
    let mut coupons = session(&kept.project, "Coupons", AgentStatus::Idle);
    coupons.model = Some("Opus".to_owned());
    coupons.spent = Some(Spent {
        dollars: 1.25,
        ..Spent::default()
    });
    let (shell, cx) = open(cx, &kept, &[&coupons]);
    cx.executor().allow_parking();
    let cockpit = cockpit(&shell, cx);
    cockpit.update(cx, |cockpit, cx| cockpit.show_settings(cx));
    frame(cx);
    let rows = [
        ids::usage_row("usage-project", kept.project.id.to_string()),
        ids::usage_row("usage-model", "Opus".to_owned()),
        ids::usage_row("usage-session", coupons.id.to_string()),
    ];
    wait_until(cx, "the rows of what was spent", |cx| {
        frame(cx);
        cx.update(|window, _| {
            rows.iter()
                .all(|row| window.try_find(row.clone()).is_some())
        })
    });
}
