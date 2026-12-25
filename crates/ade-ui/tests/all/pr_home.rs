use std::sync::Arc;

use ade_core::forge::{Followed, Outcome, Pr, PrState, Repo, Review};
use ade_core::{AgentStatus, BusEvent, GateStatus, SessionId, TaskSession};
use ade_ui::cockpit::{Change, GroupKey, HomeKey, PanelTab, sidebar_groups};
use ade_ui::ids;
use gpui_kit::base::test_support::texts;
use gpui_kit::test::TestWindowExt;
use gpui_kit::{TestAppContext, VisualTestContext, px, size};

use crate::support::forge::pr_42;
use crate::support::settings::click;
use crate::support::{cockpit, feed, frame, open, open_session, project, session};

fn numbered(number: u64, pr: Pr) -> Followed {
    let id = Repo::at("git@github.com:harbor/app.git")
        .unwrap()
        .pr(number);
    let mut followed = Followed::found(&id, "feature/splits");
    followed.seen = Some(Pr { id, ..pr });
    followed
}

fn four_kinds() -> Vec<(&'static str, HomeKey, Followed)> {
    let failed = pr_42(&[("test", Outcome::Failed)]);
    let going = pr_42(&[("test", Outcome::Runs), ("lint", Outcome::Passed)]);
    let passed = pr_42(&[("test", Outcome::Passed)]);
    let waits = Pr {
        review: Review::Awaited,
        ..passed.clone()
    };
    vec![
        ("Uneven splits", HomeKey::NeedsYou, numbered(42, failed)),
        ("Trip cover photos", HomeKey::Working, numbered(40, going)),
        ("Receipts", HomeKey::Review, numbered(38, passed)),
        ("Trip export", HomeKey::Idle, numbered(36, waits)),
    ]
}

fn told(session: SessionId, followed: Followed) -> BusEvent {
    BusEvent::Forge(session, Some(Arc::new(followed)))
}

fn on_home(cx: &mut VisualTestContext) -> String {
    frame(cx);
    cx.update(|window, _| {
        let drawn = texts(window);
        let there = drawn
            .iter()
            .filter(|text| text.path().contains(&ids::HOME_SCROLL.into()));
        let said: Vec<&str> = there.map(|text| text.text()).collect();
        said.join("\n")
    })
}

#[gpui_kit::test]
fn a_resting_session_stands_where_its_pr_puts_it(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    cx.simulate_resize(size(px(1440.), px(900.)));
    let harbor = project("harbor_app");
    let kinds = four_kinds();
    let sessions: Vec<TaskSession> = kinds
        .iter()
        .map(|(title, ..)| session(&harbor, title, AgentStatus::Idle))
        .collect();
    let mut events = vec![BusEvent::Project(Arc::new(harbor))];
    events.extend(
        sessions
            .iter()
            .map(|it| BusEvent::Session(Arc::new(it.clone()))),
    );
    let prs = sessions.iter().zip(&kinds);
    events.extend(prs.map(|(session, (_, _, pr))| told(session.id, pr.clone())));
    feed(&shell, cx, events);
    let cockpit = cockpit(&shell, cx);
    cockpit.read_with(cx, |cockpit, _| {
        let state = cockpit.state();
        for (session, (title, section, _)) in sessions.iter().zip(&kinds) {
            assert_eq!(state.section_of(session), *section, "{title}");
        }
        assert_eq!(state.needs_you_count(), 1);
        let groups = sidebar_groups(state, &[]);
        let count = |key| {
            let group = groups.iter().find(|group| group.key == key);
            group.map_or(0, |group| group.sessions.len())
        };
        assert_eq!(
            (count(GroupKey::NeedsYou), count(GroupKey::Working)),
            (1, 1)
        );
        let all: usize = groups.iter().map(|group| group.sessions.len()).sum();
        assert_eq!(all, 4);
    });
    let home = on_home(cx);
    for words in ["PR 42: test failed", "PR 40, checks: 1 of 2"] {
        assert!(home.contains(words), "{words} in {home}");
    }
    cx.update(|window, _| {
        let way = window.find(ids::home_answer(sessions[0].id));
        assert_eq!(way.label(), Some("See what failed"));
    });

    click(ids::home_answer(sessions[0].id), cx);
    cockpit.read_with(cx, |cockpit, _| {
        assert_eq!(cockpit.shown_session(), Some(sessions[0].id));
        assert!(cockpit.panel_shown());
        assert_eq!(cockpit.panel_tab(), PanelTab::Changes);
    });
}

#[gpui_kit::test]
fn the_words_of_an_agent_come_before_those_of_its_pr(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let harbor = project("harbor_app");
    let mut busy = session(&harbor, "Uneven splits", AgentStatus::Working);
    let failed = numbered(42, pr_42(&[("test", Outcome::Failed)]));
    let events = vec![
        BusEvent::Project(Arc::new(harbor)),
        BusEvent::Session(Arc::new(busy.clone())),
        told(busy.id, failed),
    ];
    feed(&shell, cx, events);
    let cockpit = cockpit(&shell, cx);
    let section = |session: &TaskSession, cx: &mut VisualTestContext| {
        cockpit.read_with(cx, |cockpit, _| cockpit.state().section_of(session))
    };
    assert_eq!(section(&busy, cx), HomeKey::Working);
    busy.agent_status = AgentStatus::Idle;
    feed(&shell, cx, vec![BusEvent::Session(Arc::new(busy.clone()))]);
    assert_eq!(section(&busy, cx), HomeKey::NeedsYou);
    let merged = Pr {
        state: PrState::Merged,
        ..pr_42(&[("test", Outcome::Failed)])
    };
    feed(&shell, cx, vec![told(busy.id, numbered(42, merged))]);
    assert_eq!(section(&busy, cx), HomeKey::Idle);
}

#[gpui_kit::test]
fn a_failed_check_is_announced_once_for_a_commit(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let harbor = project("harbor_app");
    let resting = session(&harbor, "Uneven splits", AgentStatus::Idle);
    let events = vec![
        BusEvent::Project(Arc::new(harbor)),
        BusEvent::Session(Arc::new(resting.clone())),
    ];
    feed(&shell, cx, events);
    let cockpit = cockpit(&shell, cx);
    let heard = std::rc::Rc::new(std::cell::Cell::new(0));
    let counts = heard.clone();
    let _listens = cx.update(|_, cx| {
        cx.subscribe(&cockpit, move |_, change: &Change, _| {
            if matches!(change, Change::PrNeedsYou(_)) {
                counts.set(counts.get() + 1);
            }
        })
    });
    let red = || pr_42(&[("test", Outcome::Failed)]);
    let two = pr_42(&[("test", Outcome::Failed), ("lint", Outcome::Failed)]);
    for pr in [red(), red(), two] {
        feed(&shell, cx, vec![told(resting.id, numbered(42, pr))]);
    }
    assert_eq!(heard.get(), 1);
    let next = Pr {
        head: "9f8e7d6c".to_owned(),
        ..red()
    };
    feed(&shell, cx, vec![told(resting.id, numbered(42, next))]);
    assert_eq!(heard.get(), 2);
    let green = pr_42(&[("test", Outcome::Passed)]);
    feed(&shell, cx, vec![told(resting.id, numbered(42, green))]);
    assert_eq!(heard.get(), 2, "green is no news");
}

#[gpui_kit::test]
fn the_head_of_the_chat_shows_the_sign_of_its_row(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    cx.simulate_resize(size(px(1440.), px(900.)));
    let harbor = project("harbor_app");
    let mut resting = session(&harbor, "Uneven splits", AgentStatus::ReadyForReview);
    resting.gate_status = GateStatus::Passed;
    let events = vec![
        BusEvent::Project(Arc::new(harbor)),
        BusEvent::Session(Arc::new(resting.clone())),
    ];
    feed(&shell, cx, events);
    open_session(&shell, cx, resting.id);
    let sign = |cx: &mut VisualTestContext| {
        frame(cx);
        cx.update(|window, _| {
            let sign = window.find(ids::SESSION_CHECKS);
            sign.label().unwrap_or_default().to_owned()
        })
    };
    let own = sign(cx);
    assert!(!own.contains("PR 42"), "{own}");
    let failed = numbered(42, pr_42(&[("test", Outcome::Failed)]));
    feed(&shell, cx, vec![told(resting.id, failed)]);
    let of_the_pr = sign(cx);
    assert!(of_the_pr.contains("PR 42: test failed"), "{of_the_pr}");
}
