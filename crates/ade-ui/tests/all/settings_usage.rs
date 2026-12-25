use std::sync::Arc;

use ade_core::{AgentStatus, BusEvent, Guest, PlanUsage, Spent};
use ade_ui::cockpit::CenterView;
use ade_ui::ids;
use gpui_kit::test::TestWindowExt;
use gpui_kit::{TestAppContext, px, size};

use crate::support::kept::{kept, open};
use crate::support::keys::bind;
use crate::support::pointer::bounds;
use crate::support::settings::click;
use crate::support::wakeups::pass;
use crate::support::{cockpit, feed, frame, session, wait_until};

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

#[gpui_kit::test]
fn who_does_not_tell_its_price_is_named_once(cx: &mut TestAppContext) {
    let kept = kept(0);
    let guest = |title: &str, name: &str, prompt: &str| {
        let mut known = session(&kept.project, title, AgentStatus::Idle);
        known.prompt = prompt.to_owned();
        known.with_guest(Guest::named(name.to_lowercase(), name))
    };
    let sessions = [
        guest("Coupons", "Gemini CLI", "Add coupons"),
        guest("Totals", "Gemini CLI", "Round the total"),
        guest("New session", "Antigravity", ""),
    ];
    let known: Vec<_> = sessions.iter().collect();
    let (shell, cx) = open(cx, &kept, &known);
    cx.executor().allow_parking();
    let cockpit = cockpit(&shell, cx);
    cockpit.update(cx, |cockpit, cx| cockpit.show_settings(cx));
    wait_until(cx, "who is silent", |cx| {
        frame(cx);
        cx.update(|window, _| window.find_all(ids::usage_silent("Gemini CLI")).len() == 1)
    });
    cx.update(|window, _| {
        assert!(window.try_find(ids::usage_silent("Antigravity")).is_none());
    });
}

#[gpui_kit::test]
fn the_limit_at_the_foot_leads_to_where_it_went(cx: &mut TestAppContext) {
    for nearly in [false, true] {
        let kept = kept(0);
        let mut coupons = session(&kept.project, "Coupons", AgentStatus::Idle);
        let (shell, cx) = open(cx, &kept, &[&coupons]);
        cx.simulate_resize(size(px(1440.), px(900.)));
        bind(&shell, cx);
        coupons.plan = Some(PlanUsage {
            five_hour_percent: Some(if nearly { 93 } else { 41 }),
            five_hour_resets_at: Some(ade_core::time::now() + chrono::Duration::hours(2)),
            ..PlanUsage::default()
        });
        coupons.touch();
        feed(&shell, cx, vec![BusEvent::Session(Arc::new(coupons))]);
        pass(3, cx);
        let limit = match nearly {
            true => ids::PLAN_NEAR,
            false => ids::PLAN_USAGE,
        };
        click(limit, cx);
        pass(6, cx);
        let view = cockpit(&shell, cx).read_with(cx, |cockpit, _| cockpit.view());
        assert_eq!(view, CenterView::Settings);
        let page = bounds(cx, ids::SETTINGS_SCROLL).unwrap();
        let chapter = bounds(cx, ids::SETTINGS_USAGE_CHAPTER).unwrap();
        assert!(
            chapter.top() >= page.top() - px(1.) && chapter.top() < page.center().y,
            "{chapter:?} in {page:?}"
        );
    }
}

#[gpui_kit::test]
fn a_book_that_cannot_be_read_is_not_told_as_nothing_spent(cx: &mut TestAppContext) {
    let kept = kept(0);
    kept.loses("spending");
    let coupons = session(&kept.project, "Coupons", AgentStatus::Idle);
    let (shell, cx) = open(cx, &kept, &[&coupons]);
    cx.executor().allow_parking();
    cockpit(&shell, cx).update(cx, |cockpit, cx| cockpit.show_usage(cx));
    wait_until(cx, "the answer of the book", |cx| {
        frame(cx);
        let told = cx.update(|window, _| {
            let told = window.try_find(ids::SETTINGS_USAGE_TOLD);
            told.and_then(|told| told.label().map(str::to_owned))
        });
        told.as_deref() == Some(ade_words::usage::could_not_be_read())
    });
}
