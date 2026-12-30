use std::cell::Cell;
use std::rc::Rc;
use std::sync::Arc;

use crate::support::kept::MENU;
use crate::support::keys::{has_focus, press};
use crate::support::pointer::{carry, ground_on_top};
use crate::support::wakeups::{UNTIL_IT_STANDS, let_the_toolkit_rest, nudge, pass};
use crate::support::{feed, frame, open_session, project, session};
use ade_core::{AgentStatus, BusEvent, SessionId, TaskSession};
use ade_ui::cockpit::CenterView;
use ade_ui::ids;
use ade_ui::look::ActiveLook as _;
use gpui_kit::test::TestWindowExt;
use gpui_kit::{Background, Bounds, Modifiers, MouseButton, Pixels, TestAppContext, px};

use crate::strip::{Desk, EDGE, HEAD, desk, room_of_the_lights};

#[gpui_kit::test]
fn every_session_has_a_pill_in_the_order_of_the_list_and_the_pinned_one_first(
    cx: &mut TestAppContext,
) {
    let mut desk = desk(4, cx);
    let last = desk.sessions[3].id;
    desk.cockpit
        .update(desk.cx, |cockpit, cx| cockpit.toggle_pin(last, cx));
    pass(UNTIL_IT_STANDS, desk.cx);
    let order = desk.listed();
    assert_eq!(order.len(), 4);
    assert_eq!(order[0], last, "pinned first");
    let pills: Vec<Bounds<Pixels>> = order.iter().map(|id| desk.of(ids::pill(*id))).collect();
    let capsule = desk.of(ids::STRIP_PILLS);
    for pair in pills.windows(2) {
        assert!(pair[0].right() <= pair[1].left(), "{pair:?}");
    }
    for pill in &pills {
        assert!(pill.left() >= capsule.left() && pill.right() <= capsule.right());
        assert!(pill.top() >= px(0.) && pill.bottom() <= px(HEAD));
    }
    let lights = room_of_the_lights(desk.cx);
    assert!(capsule.left() >= lights, "right of the lights: {capsule:?}");
    let plus = desk.of(ids::STRIP_NEW_SESSION);
    assert!(plus.left() >= pills[3].right(), "the plus ends the pills");
    assert!(plus.right() <= capsule.right());
}

#[gpui_kit::test]
fn a_pill_says_its_session_by_a_sign_a_name_and_a_dot_when_it_waits(cx: &mut TestAppContext) {
    let mut desk = desk(2, cx);
    let (works, asks) = (desk.sessions[0].clone(), desk.sessions[1].clone());
    desk.tells(&asks, AgentStatus::NeedsYou);
    for session in [&works, &asks] {
        let pill = desk.of(ids::pill(session.id));
        let sign = desk.of(ids::own_sign("strip", session.id));
        assert!(sign.left() >= pill.left() && sign.right() <= pill.right());
    }
    let mut told: Vec<String> = desk.cx.update(|window, _| {
        let shown = gpui_kit::base::test_support::texts(window);
        let pills = gpui_kit::ElementId::from(ids::STRIP_PILLS);
        let own = shown.iter().filter(|text| text.path().contains(&pills));
        own.map(|text| text.text().to_string()).collect()
    });
    told.sort();
    assert_eq!(told, ["Task 0", "Task 1"], "the names stand in the pills");
    assert!(!desk.sees(ids::pill_waits(works.id)));
    let dot = desk.of(ids::pill_waits(asks.id));
    let pill = desk.of(ids::pill(asks.id));
    let name_ends = desk.of(ids::own_sign("strip", asks.id)).right();
    assert!(
        dot.left() > name_ends && dot.right() <= pill.right(),
        "after the name"
    );
    let waits = desk.cx.update(|_, cx| cx.look().state.waits);
    let ground = ground_on_top(desk.cx, dot.center());
    let ground = ground.and_then(|ground| ground.as_solid());
    let amber = ground.expect("the dot is one flat fill");
    assert!(
        (amber.h - waits.h).abs() < 0.05 && amber.a == 1.0,
        "the amber of what waits, whole: {amber:?}"
    );
    assert!(
        dot.size.width <= px(10.),
        "a dot, not a ring round the pill"
    );
    let spoken = desk.name_of(ids::pill(asks.id)).unwrap_or_default();
    assert!(
        spoken.contains("Task 1") && spoken.contains("needs you"),
        "the state is said in words too: {spoken}"
    );
    let calm = desk.name_of(ids::pill(works.id)).unwrap_or_default();
    assert!(
        calm.contains("Task 0") && !calm.contains("needs you"),
        "{calm}"
    );
}

#[gpui_kit::test]
fn a_click_on_a_pill_opens_its_session_and_alt_opens_it_beside(cx: &mut TestAppContext) {
    let mut desk = desk(3, cx);
    let order = desk.listed();
    desk.click(ids::pill(order[1]));
    assert_eq!(desk.shown(), Some(order[1]));
    assert_eq!(desk.view(), CenterView::Session);
    let beside = ids::pill(order[2]);
    desk.cx.update(|window, cx| {
        window.click_with_modifiers(beside, Modifiers::alt(), cx);
    });
    pass(UNTIL_IT_STANDS, desk.cx);
    let stands = desk
        .cockpit
        .read_with(desk.cx, |cockpit, _| cockpit.beside_shown());
    assert_eq!(stands, Some(order[2]), "alt-click opens it beside");
    assert_eq!(desk.shown(), Some(order[1]), "and the first one stays");
}

#[gpui_kit::test]
fn a_right_click_on_a_pill_opens_the_menu_of_its_session(cx: &mut TestAppContext) {
    let mut desk = desk(2, cx);
    let order = desk.listed();
    let at = desk.of(ids::pill(order[1])).center();
    assert!(!desk.sees(MENU));
    desk.cx
        .simulate_mouse_down(at, MouseButton::Right, Modifiers::default());
    desk.cx
        .simulate_mouse_up(at, MouseButton::Right, Modifiers::default());
    frame(desk.cx);
    assert!(desk.sees(MENU), "the menu of the session");
    assert_eq!(desk.shown(), None, "a right click opens nothing");
    press(desk.cx, "down");
    press(desk.cx, "enter");
    frame(desk.cx);
    assert!(desk.has_a_dialog(), "its first act asks for a name");
    assert!(desk.sees(ids::QUESTION_NAME));
}

#[gpui_kit::test]
fn a_pill_of_a_session_beside_wears_the_plate_of_glass(cx: &mut TestAppContext) {
    let mut desk = desk(3, cx);
    let order = desk.listed();
    open_session(&desk.shell, desk.cx, order[0]);
    pass(UNTIL_IT_STANDS, desk.cx);
    desk.cx.update(|window, cx| {
        window.click_with_modifiers(ids::pill(order[1]), Modifiers::alt(), cx);
    });
    pass(UNTIL_IT_STANDS, desk.cx);
    let stands = desk
        .cockpit
        .read_with(desk.cx, |cockpit, _| cockpit.beside_shown());
    assert_eq!(stands, Some(order[1]));
    let selected = |desk: &mut Desk<'_>, id| {
        desk.cx
            .update(|window, _| window.find(ids::pill(id)).selected())
    };
    assert_eq!(selected(&mut desk, order[0]), Some(true));
    assert_eq!(selected(&mut desk, order[1]), Some(false));
    assert!(desk.sees(ids::STRIP_PLATE));
    let glass = desk.cx.update(|_, cx| cx.look().glass);
    let lit = |desk: &mut Desk<'_>, id| {
        let pill = desk.of(ids::pill(id));
        ground_on_top(desk.cx, pill.center())
            .and_then(|ground| ground.as_solid())
            .is_some_and(|mark| (mark.h - glass.plate_lit.h).abs() < 0.05)
    };
    assert!(
        lit(&mut desk, order[1]),
        "the beside pill wears the plate of glass"
    );
    assert!(
        !lit(&mut desk, order[2]),
        "a calm pill stays without the plate"
    );
}

#[gpui_kit::test]
fn a_pill_carried_onto_the_chat_opens_its_session_beside(cx: &mut TestAppContext) {
    let mut desk = desk(3, cx);
    let order = desk.listed();
    open_session(&desk.shell, desk.cx, order[0]);
    pass(UNTIL_IT_STANDS, desk.cx);
    let pill = desk.of(ids::pill(order[2])).center();
    let head = desk.of(ids::SESSION_HEAD);
    let right = gpui_kit::point(
        head.right() - head.size.width * 0.2,
        head.bottom() + px(260.),
    );
    carry(desk.cx, pill, right);
    pass(UNTIL_IT_STANDS, desk.cx);
    let stands = desk
        .cockpit
        .read_with(desk.cx, |cockpit, _| cockpit.beside_shown());
    assert_eq!(stands, Some(order[2]));
}

#[gpui_kit::test]
fn the_pills_are_one_stop_of_the_keyboard_and_left_and_right_walk_them(cx: &mut TestAppContext) {
    let mut desk = desk(4, cx);
    let order = desk.listed();
    open_session(&desk.shell, desk.cx, order[1]);
    let focused = |desk: &mut Desk<'_>| -> Vec<usize> {
        let held = (0..order.len()).filter(|at| has_focus(desk.cx, ids::pill(order[*at])));
        held.collect()
    };
    let mut met = Vec::new();
    for _ in 0..40 {
        press(desk.cx, "tab");
        let held = focused(&mut desk);
        if !held.is_empty() {
            met.push(held);
        }
    }
    assert!(met.len() <= 2, "one stop in a round of the window: {met:?}");
    while focused(&mut desk).is_empty() {
        press(desk.cx, "tab");
    }
    assert_eq!(focused(&mut desk), [1], "it begins at the open session");
    press(desk.cx, "right");
    assert_eq!(focused(&mut desk), [2]);
    assert_eq!(desk.shown(), Some(order[1]), "walking opens nothing");
    press(desk.cx, "enter");
    assert_eq!(desk.shown(), Some(order[2]));
    press(desk.cx, "left");
    press(desk.cx, "left");
    assert_eq!(focused(&mut desk), [0]);
    press(desk.cx, "left");
    assert_eq!(focused(&mut desk), [0], "it stops at the first");
    press(desk.cx, "end");
    assert_eq!(focused(&mut desk), [3]);
    press(desk.cx, "home");
    assert_eq!(focused(&mut desk), [0]);
    press(desk.cx, "shift-f10");
    frame(desk.cx);
    assert!(desk.sees(MENU), "the menu key opens the menu of the pill");
}

#[gpui_kit::test]
fn a_working_pill_runs_its_sign_until_motion_is_reduced(cx: &mut TestAppContext) {
    let desk = desk(1, cx);
    let works = desk.sessions[0].id;
    open_session(&desk.shell, desk.cx, works);
    pass(UNTIL_IT_STANDS, desk.cx);
    let_the_toolkit_rest(desk.cx);
    let mark = desk
        .shell
        .read_with(desk.cx, |shell, cx| {
            shell
                .strip()
                .read_with(cx, |strip, _| strip.running_of(works))
        })
        .expect("a working pill holds its running mark");
    let woken = Rc::new(Cell::new(0));
    let heard = woken.clone();
    let _watching = desk
        .cx
        .update(|_, cx| cx.observe(&mark, move |_, _| heard.set(heard.get() + 1)));
    let asked: usize = (0..40).map(|_| nudge(desk.cx)).sum();
    assert!(
        woken.get() > 0,
        "a working pill asks for frames: woke {}, nudged {asked}",
        woken.get()
    );
    desk.cx.update(|_, cx| cx.set_reduce_motion(true));
    pass(UNTIL_IT_STANDS, desk.cx);
    let_the_toolkit_rest(desk.cx);
    woken.set(0);
    let _ = (0..40).map(|_| nudge(desk.cx)).sum::<usize>();
    assert_eq!(
        woken.get(),
        0,
        "with reduced motion the working pill stands still"
    );
}

#[gpui_kit::test]
fn a_plate_lies_under_the_open_pill_and_glides_to_the_next(cx: &mut TestAppContext) {
    let mut desk = desk(4, cx);
    let order = desk.listed();
    assert!(!desk.sees(ids::STRIP_PLATE), "on Home no pill is chosen");
    open_session(&desk.shell, desk.cx, order[0]);
    pass(UNTIL_IT_STANDS, desk.cx);
    let under = |desk: &mut Desk<'_>, at: usize| {
        let (plate, pill) = (desk.of(ids::STRIP_PLATE), desk.of(ids::pill(order[at])));
        (plate.left() - pill.left()).abs() <= px(0.5) && plate.size == pill.size
    };
    assert!(under(&mut desk, 0));
    let glass = desk.cx.update(|_, cx| cx.look().glass);
    let plate = desk.of(ids::STRIP_PLATE);
    let painted = desk.cx.update(|window, _| {
        let at = plate.center().scale(window.scale_factor());
        let quads = window.painted_quads().into_iter();
        let under = quads.filter(|quad| quad.bounds.contains(&at));
        under.map(|quad| quad.background).collect::<Vec<_>>()
    });
    assert!(
        painted.contains(&Background::from(glass.plate_lit)),
        "a flat plate of glass: {painted:?}"
    );
    let from = desk.of(ids::STRIP_PLATE).left();
    let to = desk.of(ids::pill(order[3])).left();
    open_session(&desk.shell, desk.cx, order[3]);
    pass(4, desk.cx);
    let on_its_way = desk.of(ids::STRIP_PLATE).left();
    assert!(
        on_its_way > from && on_its_way < to,
        "{from:?} {on_its_way:?} {to:?}"
    );
    pass(UNTIL_IT_STANDS, desk.cx);
    assert!(under(&mut desk, 3), "it ends under the pill");
    let_the_toolkit_rest(desk.cx);
    assert_eq!(nudge(desk.cx), 0, "and asks for no frame at rest");

    desk.cx.update(|_, cx| cx.set_reduce_motion(true));
    open_session(&desk.shell, desk.cx, order[1]);
    frame(desk.cx);
    assert!(
        under(&mut desk, 1),
        "with reduced motion it is simply there"
    );
}

#[gpui_kit::test]
fn pills_that_have_no_room_lose_their_names_and_then_fold_into_more(cx: &mut TestAppContext) {
    let mut desk = desk(12, cx);
    let order = desk.listed();
    let names = |desk: &mut Desk<'_>| -> usize {
        desk.cx.update(|window, _| {
            let shown = gpui_kit::base::test_support::texts(window);
            let pills = gpui_kit::ElementId::from(ids::STRIP_PILLS);
            let own = shown.iter().filter(|text| text.path().contains(&pills));
            own.filter(|text| text.text().starts_with("Task")).count()
        })
    };
    let fits = |desk: &mut Desk<'_>, width: f32| {
        let capsule = desk.of(ids::STRIP_PILLS);
        let room = desk.of(ids::STRIP_ROOM);
        assert!(
            capsule.right() <= room.right() + px(0.5),
            "at {width}: {capsule:?} in {room:?}"
        );
        let tools = desk.of(ids::STRIP_SEARCH);
        assert!(capsule.right() < tools.left(), "at {width}");
        assert!(tools.right() <= px(width - EDGE) + px(0.5), "at {width}");
    };
    let wide = names(&mut desk);
    assert!(
        wide >= 11,
        "at 1440 twelve sessions keep their names, whole, but for the last: {wide}"
    );
    fits(&mut desk, 1440.);
    desk.wide(1000., 800.);
    let some = names(&mut desk);
    assert!(
        some > 0 && some < 12,
        "names come as room comes, the first ones first: {some}"
    );
    assert!(order.iter().all(|id| desk.sees(ids::pill(*id))));
    fits(&mut desk, 1000.);
    desk.wide(880., 640.);
    assert!(
        order.iter().all(|id| desk.sees(ids::pill(*id))),
        "twelve signs fit at 880"
    );
    assert!(!desk.sees(ids::STRIP_MORE));
    fits(&mut desk, 880.);

    let harbor = project("harbor_app");
    let more: Vec<TaskSession> = (12..40)
        .map(|at| session(&harbor, &format!("Task {at}"), AgentStatus::Working))
        .collect();
    let events = more.iter().cloned();
    let events = events.map(|session| BusEvent::Session(Arc::new(session)));
    feed(&desk.shell, desk.cx, events.collect());
    pass(UNTIL_IT_STANDS, desk.cx);
    let order = desk.listed();
    assert_eq!(order.len(), 40);
    fits(&mut desk, 880.);
    let seen: Vec<SessionId> = order
        .iter()
        .copied()
        .filter(|id| desk.sees(ids::pill(*id)))
        .collect();
    assert!(seen.len() < 40 && seen.len() >= 8, "{}", seen.len());
    let folded = desk.name_of(ids::STRIP_MORE).unwrap_or_default();
    assert_eq!(folded, format!("{} more", 40 - seen.len()));
    let hidden = *order.last().unwrap();
    assert!(!seen.contains(&hidden));
    open_session(&desk.shell, desk.cx, hidden);
    pass(UNTIL_IT_STANDS, desk.cx);
    assert!(desk.sees(ids::pill(hidden)), "the open one is never folded");
    assert!(desk.sees(ids::STRIP_PLATE));
    desk.click(ids::STRIP_MORE);
    assert!(desk.sees(MENU), "the rest stand in a menu");
    press(desk.cx, "down");
    press(desk.cx, "enter");
    pass(UNTIL_IT_STANDS, desk.cx);
    let opened = desk.shown();
    assert!(
        opened.is_some() && opened != Some(hidden),
        "a row of it opens its session"
    );
}
