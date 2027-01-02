use std::sync::Arc;

use ade_core::{AgentStatus, BusEvent, TaskSession};
use ade_ui::ids;
use gpui_kit::test::TestWindowExt as _;
use gpui_kit::{Pixels, TestAppContext, VisualTestContext, px, size};

use crate::strip::desk;
use crate::support::wakeups::{UNTIL_IT_STANDS, pass};
use crate::support::{feed, open, open_session, project, session};

const A_SHORT_NAME: Pixels = px(72.);
const TITLES: [&str; 12] = [
    "Uneven splits for shared expenses",
    "Supercalifragilistic expialidocious reconciliation rounding",
    "Biometric unlock on the sign-in screen",
    "Tax",
    "Invoice table: sticky header and column resize",
    "Idempotency keys for POST /transfers",
    "Make the total right after a refund has come back",
    "Rate limit headers on /accounts",
    "Translate the cards and the letters into Kazakh",
    "Fix",
    "Keep the last filter when the page opens again",
    "Show why a payment was declined by the bank",
];

struct Seen {
    names: Vec<String>,
    pills: usize,
    spare: Pixels,
}

fn seen(cx: &mut VisualTestContext, sessions: &[TaskSession]) -> Seen {
    cx.update(|window, _| {
        let capsule = gpui_kit::ElementId::from(ids::STRIP_PILLS);
        let shown = gpui_kit::base::test_support::texts(window);
        let own = shown.iter().filter(|text| text.path().contains(&capsule));
        let names = own.map(|text| text.text().to_string()).collect();
        let room = window.find(ids::STRIP_ROOM).bounds();
        let pills = sessions.iter();
        let pills = pills.filter(|one| window.try_find(ids::pill(one.id)).is_some());
        Seen {
            names,
            pills: pills.count(),
            spare: room.right() - window.find(ids::STRIP_PILLS).bounds().right(),
        }
    })
}

#[gpui_kit::test]
fn no_room_stays_empty_while_a_pill_has_no_name(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let harbor = project("harbor_app");
    let status = |at: usize| match at % 4 {
        2 => AgentStatus::NeedsYou,
        _ => AgentStatus::Working,
    };
    let titles = TITLES.iter().enumerate();
    let all: Vec<TaskSession> = titles
        .map(|(at, title)| session(&harbor, title, status(at)))
        .collect();
    feed(&shell, cx, vec![BusEvent::Project(Arc::new(harbor))]);
    for count in [6, 12] {
        let sessions = &all[..count];
        let told = sessions.iter().cloned();
        let told = told.map(|one| BusEvent::Session(Arc::new(one)));
        feed(&shell, cx, told.collect());
        for open in [0, 1] {
            open_session(&shell, cx, sessions[open].id);
            for width in [880., 1000., 1440.] {
                cx.simulate_resize(size(px(width), px(900.)));
                pass(UNTIL_IT_STANDS, cx);
                let Seen {
                    names,
                    pills,
                    spare,
                } = seen(cx, sessions);
                let told = format!("{count} at {width}, {open} open: {spare:?} {names:?}");
                assert!(spare >= px(-0.5), "{told}");
                let begins = TITLES[open].split(' ').next().unwrap_or_default();
                assert!(names.iter().any(|name| name.starts_with(begins)), "{told}");
                if names.len() < pills || pills < count {
                    assert!(spare < A_SHORT_NAME, "{told}");
                }
            }
        }
    }
}

#[gpui_kit::test]
fn of_many_pills_nobody_is_named_over_the_head_of_another(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let harbor = project("harbor_app");
    let titles = TITLES.iter().chain(&TITLES[..6]).enumerate();
    let sessions: Vec<TaskSession> = titles
        .map(|(at, title)| match at {
            0 | 1 => session(&harbor, title, AgentStatus::NeedsYou),
            _ => session(&harbor, &format!("{title} {at}"), AgentStatus::Working),
        })
        .collect();
    let told = sessions.iter().cloned();
    let told = told.map(|one| BusEvent::Session(Arc::new(one)));
    let harbor = BusEvent::Project(Arc::new(harbor));
    feed(&shell, cx, [harbor].into_iter().chain(told).collect());
    for width in (880..=2400).step_by(40) {
        cx.simulate_resize(size(px(width as f32), px(900.)));
        pass(UNTIL_IT_STANDS, cx);
        let in_order: Vec<bool> = cx.update(|window, _| {
            let shown = gpui_kit::base::test_support::texts(window);
            let pills = sessions.iter().map(|one| ids::pill(one.id));
            let pills = pills.filter(|pill| window.try_find(pill.clone()).is_some());
            let is_named = pills.map(|pill| shown.iter().any(|text| text.path().contains(&pill)));
            is_named.collect()
        });
        let first_bare = in_order.iter().position(|is_named| !is_named);
        let after = first_bare.map_or(&[][..], |at| &in_order[at..]);
        assert!(!after.contains(&true), "at {width}: {in_order:?}");
    }
}

#[gpui_kit::test]
fn an_ended_session_that_is_open_has_its_pill(cx: &mut TestAppContext) {
    let mut desk = desk(2, cx);
    let ended = desk.sessions[1].clone();
    desk.tells(&ended, AgentStatus::Done);
    let first = desk.sessions[0].id;
    open_session(&desk.shell, desk.cx, first);
    pass(UNTIL_IT_STANDS, desk.cx);
    assert!(!desk.sees(ids::pill(ended.id)), "nobody looks at it");
    open_session(&desk.shell, desk.cx, ended.id);
    pass(UNTIL_IT_STANDS, desk.cx);
    assert!(desk.sees(ids::pill(ended.id)), "what is open has its pill");
    assert!(desk.sees(ids::pill(first)));
    open_session(&desk.shell, desk.cx, first);
    pass(UNTIL_IT_STANDS, desk.cx);
    assert!(!desk.sees(ids::pill(ended.id)), "and it leaves with it");
}
