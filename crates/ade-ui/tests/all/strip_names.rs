use std::sync::Arc;

use crate::support::kept::MENU;
use crate::support::pointer::ground_on_top;
use crate::support::wakeups::{UNTIL_IT_STANDS, pass};
use crate::support::{feed, open_session, project, session};
use ade_core::{AgentStatus, BusEvent, SessionId, TaskSession};
use ade_ui::ids;
use ade_ui::look::ActiveLook as _;
use gpui_kit::component::ActiveTheme as _;
use gpui_kit::test::TestWindowExt as _;
use gpui_kit::{Pixels, TestAppContext, px};

use crate::strip::desk;

#[gpui_kit::test]
fn a_session_whose_checks_fell_has_a_cross_and_not_the_dot_of_a_question(cx: &mut TestAppContext) {
    let mut desk = desk(2, cx);
    let fell = desk.sessions[1].clone();
    desk.tells(&fell, AgentStatus::GateFailed);
    assert!(!desk.sees(ids::pill_waits(fell.id)), "it asks nothing");
    let cross = desk.of(ids::pill_fell(fell.id));
    let pill = desk.of(ids::pill(fell.id));
    assert!(cross.right() <= pill.right() && cross.left() > pill.left());
    let spoken = desk.name_of(ids::pill(fell.id)).unwrap_or_default();
    assert!(
        spoken.contains("failed"),
        "and it is said in words: {spoken}"
    );
}

#[gpui_kit::test]
fn the_open_pill_keeps_its_name_and_a_short_name_leaves_its_room_to_a_long_one(
    cx: &mut TestAppContext,
) {
    let (shell, cx) = crate::support::open(cx, None);
    crate::support::keys::bind(&shell, cx);
    let harbor = project("harbor_app");
    let titles = [
        "Biometric unlock on the sign-in screen",
        "Tax",
        "Invoice table with a sticky header",
        "Fix",
        "Uneven splits for shared expenses",
        "Rates",
    ];
    let sessions: Vec<TaskSession> = titles
        .iter()
        .map(|title| session(&harbor, title, AgentStatus::Working))
        .collect();
    let mut events = vec![BusEvent::Project(Arc::new(harbor))];
    events.extend(
        sessions
            .iter()
            .cloned()
            .map(|it| BusEvent::Session(Arc::new(it))),
    );
    feed(&shell, cx, events);
    open_session(&shell, cx, sessions[5].id);
    let named = |cx: &mut gpui_kit::VisualTestContext| -> Vec<(String, Pixels)> {
        cx.update(|window, _| {
            let shown = gpui_kit::base::test_support::texts(window);
            let pills = gpui_kit::ElementId::from(ids::STRIP_PILLS);
            let own = shown.iter().filter(|text| text.path().contains(&pills));
            own.map(|text| (text.text().to_string(), text.bounds().size.width))
                .collect()
        })
    };
    for width in [1440., 1240., 1184.] {
        cx.simulate_resize(gpui_kit::size(px(width), px(900.)));
        pass(UNTIL_IT_STANDS, cx);
        let told = named(cx);
        let width_of = |name: &str| told.iter().find(|(said, _)| said == name).map(|it| it.1);
        assert!(
            width_of("Rates").is_some(),
            "the open pill is named at {width}: {told:?}"
        );
        let (short, long) = (
            width_of("Tax"),
            told.iter().map(|it| it.1).fold(px(0.), Pixels::max),
        );
        assert!(
            short.is_some(),
            "a short name stands whole at {width}: {told:?}"
        );
        assert!(
            long > short.unwrap_or_default() * 2.,
            "and a long one has more room than a short one at {width}: {told:?}"
        );
        let (capsule, room) = cx.update(|window, _| {
            let capsule = window.find(ids::STRIP_PILLS).bounds();
            (capsule, window.find(ids::STRIP_ROOM).bounds())
        });
        assert!(capsule.right() <= room.right() + px(0.5), "at {width}");
    }
}

#[gpui_kit::test]
fn the_menu_of_the_rest_lists_them_all_with_their_signs_and_says_who_waits(
    cx: &mut TestAppContext,
) {
    let mut desk = desk(40, cx);
    desk.wide(880., 678.);
    assert!(desk.sees(ids::STRIP_MORE) && !desk.sees(ids::STRIP_MORE_WAITS));
    let asking = desk.sessions.iter().map(|session| {
        let mut asks = session.clone();
        asks.agent_status = AgentStatus::NeedsYou;
        asks.attention = Some("Allow Bash: make".to_owned());
        asks.touch();
        BusEvent::Session(Arc::new(asks))
    });
    let asking: Vec<BusEvent> = asking.collect();
    feed(&desk.shell, desk.cx, asking);
    pass(UNTIL_IT_STANDS, desk.cx);
    let order = desk.listed();
    let hidden: Vec<SessionId> = order
        .iter()
        .copied()
        .filter(|id| !desk.sees(ids::pill(*id)))
        .collect();
    assert!(
        hidden.len() > 24,
        "more than a menu used to show: {}",
        hidden.len()
    );
    assert!(
        desk.sees(ids::STRIP_MORE_WAITS),
        "the door says that somebody inside waits"
    );
    let named = desk.name_of(ids::STRIP_MORE).unwrap_or_default();
    let all = hidden.len();
    assert_eq!(named, format!("{all} more, {all} need you"));
    desk.click(ids::STRIP_MORE);
    pass(UNTIL_IT_STANDS, desk.cx);
    assert!(desk.sees(MENU));
    let listed = hidden
        .iter()
        .filter(|id| desk.sees(ids::pill_in_more(**id)));
    assert_eq!(listed.count(), all, "every one of them is in the menu");
    let row = desk.of(ids::pill_in_more(hidden[0]));
    let sign = desk.of(ids::own_sign("strip-more", hidden[0]));
    assert!(
        row.contains(&sign.center()),
        "a row begins with the sign of its session"
    );
    let waits = desk.cx.update(|_, cx| cx.look().state.waits);
    let at_the_end = gpui_kit::point(row.right() - px(4.), row.center().y);
    let mark = ground_on_top(desk.cx, at_the_end).and_then(|ground| ground.as_solid());
    let mark = mark.expect("a row ends with the mark of its state");
    assert!(
        (mark.h - waits.h).abs() < 0.05,
        "the amber dot of a question: {mark:?}"
    );
}

#[gpui_kit::test]
fn the_menu_of_the_rest_shows_a_cross_when_checks_fell_as_the_pill_does(cx: &mut TestAppContext) {
    let mut desk = desk(40, cx);
    desk.wide(880., 678.);
    let open = desk.sessions[0].id;
    open_session(&desk.shell, desk.cx, open);
    let failed: Vec<BusEvent> = desk
        .sessions
        .iter()
        .skip(1)
        .map(|session| {
            let mut failed = session.clone();
            failed.agent_status = AgentStatus::GateFailed;
            failed.touch();
            BusEvent::Session(Arc::new(failed))
        })
        .collect();
    feed(&desk.shell, desk.cx, failed);
    pass(UNTIL_IT_STANDS, desk.cx);
    assert!(desk.sees(ids::STRIP_MORE));
    let hidden: Vec<SessionId> = desk
        .listed()
        .into_iter()
        .filter(|id| *id != open && !desk.sees(ids::pill(*id)))
        .collect();
    let fell = *hidden.first().expect("a fallen session stays in +N");
    desk.click(ids::STRIP_MORE);
    assert!(desk.sees(MENU));
    assert!(
        desk.sees(ids::pill_fell_in_more(fell)),
        "the menu uses the same cross as a pill"
    );
    assert!(!desk.sees(ids::pill_waits_in_more(fell)));
    let danger = desk.cx.update(|_, cx| cx.theme().danger);
    let cross = desk.of(ids::pill_fell_in_more(fell));
    let at = gpui_kit::point(cross.center().x, cross.center().y);
    let mark = ground_on_top(desk.cx, at).and_then(|ground| ground.as_solid());
    let mark = mark.expect("the cross is painted");
    assert!(
        (mark.h - danger.h).abs() < 0.05,
        "the same red as a pill: {mark:?}"
    );
}
