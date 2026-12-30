use ade_core::TaskSession;
use ade_ui::cockpit::CenterView;
use ade_ui::look::{self, ActiveLook as _};
use ade_ui::{Shell, ids, prefs};
use gpui_kit::component::WindowExt as _;
use gpui_kit::test::TestWindowExt as _;
use gpui_kit::{Bounds, Entity, Pixels, TestAppContext, VisualTestContext, point, px, size};

use crate::composer_island::laid_in;
use crate::support::keys::{bind, press};
use crate::support::pointer::{bounds, click_on};
use crate::support::wakeups::pass;
use crate::support::{cockpit, feed, frame, open, open_session, world};

const RESTED: usize = 30;
const COMES: usize = 11;
const GROWS: usize = 27;
const SHRINKS: usize = 23;
const NEAR: Pixels = px(8.);
const HALF_WAY: usize = 4;

struct Desk<'a> {
    shell: Entity<Shell>,
    running: TaskSession,
    cx: &'a mut VisualTestContext,
}

fn desk(cx: &mut TestAppContext) -> Desk<'_> {
    let (shell, cx) = open(cx, None);
    cx.update(|_, cx| look::wear(look::usual(), false, cx));
    cx.simulate_resize(size(px(1440.), px(900.)));
    let (_, running, _, events) = world();
    feed(&shell, cx, events);
    bind(&shell, cx);
    pass(RESTED, cx);
    Desk { shell, running, cx }
}

fn sheet(cx: &mut VisualTestContext) -> Option<Bounds<Pixels>> {
    bounds(cx, ids::PALETTE)
}

fn island(cx: &mut VisualTestContext) -> Option<Bounds<Pixels>> {
    cx.update(|window, _| {
        let island = window.try_find(ids::HOME_COMMAND);
        let seen = island.filter(|island| island.visible());
        seen.map(|island| island.bounds())
    })
}

fn clicks_the_search_row(cx: &mut VisualTestContext) {
    let row = bounds(cx, ids::STRIP_SEARCH).expect("the search row");
    click_on(cx, row.center());
}

fn clicks_the_island(cx: &mut VisualTestContext) -> Bounds<Pixels> {
    let island = island(cx).expect("the command island");
    click_on(
        cx,
        point(island.left() + island.size.height, island.center().y),
    );
    island
}

fn clicks_beside(cx: &mut VisualTestContext, sheet: Bounds<Pixels>) {
    click_on(cx, point(sheet.left() / 2., sheet.center().y));
}

fn where_it_rests(cx: &mut VisualTestContext) -> Bounds<Pixels> {
    press(cx, "cmd-k");
    pass(RESTED, cx);
    let rest = sheet(cx).expect("an open palette");
    press(cx, "escape");
    pass(RESTED, cx);
    rest
}

fn is_open(cx: &mut VisualTestContext) -> bool {
    cx.update(|window, cx| window.has_active_dialog(cx))
}

fn grows_to(cx: &mut VisualTestContext, from: Bounds<Pixels>, rest: Bounds<Pixels>) {
    let mut before = sheet(cx).expect("an open palette");
    assert_eq!(before, from, "it begins as the island it grows out of");
    for _ in 0..GROWS {
        pass(1, cx);
        let now = sheet(cx).expect("it stays");
        assert!(
            now.top() <= before.top() && now.top() >= rest.top(),
            "it only rises: {now:?}"
        );
        assert!(
            now.size.height >= before.size.height && now.size.width >= before.size.width,
            "it only grows: {now:?}"
        );
        before = now;
    }
    assert_eq!(before, rest, "the pointer ends where a key begins");
    assert_eq!(pass(RESTED, cx), 0, "and then nothing moves");
}

#[gpui_kit::test]
fn from_the_keyboard_the_palette_is_there_and_gone_at_once(cx: &mut TestAppContext) {
    let Desk { cx, .. } = desk(cx);
    let rest = where_it_rests(cx);
    let stood = island(cx).expect("the island stands on Home");

    press(cx, "cmd-k");
    assert_eq!(sheet(cx), Some(rest), "it stands in its first frame");
    assert_eq!(island(cx), None, "the island is the palette now");
    for _ in 0..COMES {
        pass(1, cx);
        assert_eq!(sheet(cx), Some(rest), "and never moves");
    }
    assert_eq!(pass(RESTED, cx), 0, "it asks for no frame at rest");

    press(cx, "escape");
    assert_eq!(sheet(cx), None, "Escape leaves nothing behind");
    assert!(!is_open(cx));
    assert_eq!(island(cx), Some(stood), "the island is back where it stood");
}

#[gpui_kit::test]
fn on_home_the_pointer_lets_the_palette_grow_out_of_the_island(cx: &mut TestAppContext) {
    let Desk { cx, .. } = desk(cx);
    let rest = where_it_rests(cx);

    let stood = clicks_the_island(cx);
    grows_to(cx, stood, rest);
    assert!(stood.top() > rest.bottom(), "it came from below");
    let glass = cx.update(|_, cx| cx.look().glass);
    let (fills, edges) = laid_in(cx, rest);
    assert_eq!(fills, vec![glass.overlay], "what covers islands is opaque");
    assert_eq!((glass.overlay.a, edges), (1.0, vec![glass.hair]));
    press(cx, "escape");
    assert_eq!(sheet(cx), None, "a key still closes it at once");

    clicks_the_search_row(cx);
    grows_to(cx, stood, rest);
}

#[gpui_kit::test]
fn a_click_beside_the_palette_lets_it_go_back_into_the_island(cx: &mut TestAppContext) {
    let Desk { cx, .. } = desk(cx);
    let rest = where_it_rests(cx);
    let stood = clicks_the_island(cx);
    pass(RESTED, cx);

    clicks_beside(cx, rest);
    let mut before = sheet(cx).expect("it is on its way");
    assert_eq!(before, rest, "it leaves from where it stood");
    let mut frames = 0;
    while let Some(now) = sheet(cx) {
        assert!(is_open(cx) && frames < SHRINKS, "it is gone in time");
        assert!(
            now.top() >= before.top() && now.bottom() <= stood.bottom(),
            "it only sinks: {now:?}"
        );
        assert!(now.size.height <= before.size.height, "and only shrinks");
        before = now;
        pass(1, cx);
        frames += 1;
    }
    assert!(
        before.top() > rest.bottom(),
        "the last frame is near the island"
    );
    pass(RESTED, cx);
    assert!(!is_open(cx));
    assert_eq!(island(cx), Some(stood));
    assert_eq!(pass(RESTED, cx), 0);
}

#[gpui_kit::test]
fn in_a_session_the_palette_settles_from_just_above(cx: &mut TestAppContext) {
    let Desk { shell, running, cx } = desk(cx);
    open_session(&shell, cx, running.id);
    pass(RESTED, cx);
    assert_eq!(island(cx), None, "a session has no command island");
    let rest = where_it_rests(cx);

    clicks_the_search_row(cx);
    let begins = sheet(cx).expect("an open palette");
    let away = rest.top() - begins.top();
    assert!(away > px(0.) && away <= NEAR, "{begins:?} of {rest:?}");
    assert_eq!(begins.size.width, rest.size.width);
    let mut before = begins.top();
    for _ in 0..COMES {
        pass(1, cx);
        let now = sheet(cx).expect("it stays").top();
        assert!(now >= before && now <= rest.top(), "it only settles: {now}");
        before = now;
    }
    assert_eq!(sheet(cx), Some(rest), "at rest within a fifth of a second");
    assert_eq!(pass(RESTED, cx), 0);

    press(cx, "escape");
    assert_eq!(sheet(cx), None, "a key still closes it at once");
}

#[gpui_kit::test]
fn with_reduced_motion_the_pointer_opens_and_closes_it_at_once(cx: &mut TestAppContext) {
    let Desk { cx, .. } = desk(cx);
    let rest = where_it_rests(cx);
    cx.update(|_, cx| prefs::change(cx, |prefs| prefs.reduce_motion = Some(true)));
    frame(cx);

    clicks_the_island(cx);
    assert_eq!(sheet(cx), Some(rest));
    pass(COMES, cx);
    assert_eq!(sheet(cx), Some(rest));
    assert_eq!(pass(RESTED, cx), 0);
    clicks_beside(cx, rest);
    pass(2, cx);
    assert_eq!(sheet(cx), None);
    assert!(!is_open(cx));

    clicks_the_search_row(cx);
    assert_eq!(sheet(cx), Some(rest));
}

#[gpui_kit::test]
fn a_click_on_the_palette_or_beside_it_reaches_nothing_beneath(cx: &mut TestAppContext) {
    let Desk { cx, .. } = desk(cx);
    let rest = where_it_rests(cx);
    let beneath = bounds(cx, ids::STRIP_NEW_SESSION).expect("a door outside the palette");
    assert!(
        beneath.bottom() <= rest.top()
            || beneath.right() <= rest.left()
            || beneath.left() >= rest.right(),
        "the door lies outside the palette"
    );

    press(cx, "cmd-k");
    click_on(cx, point(rest.left() + px(2.), rest.top() + px(2.)));
    pass(RESTED, cx);
    assert_eq!(sheet(cx), Some(rest), "a click on the sheet leaves it open");

    click_on(cx, beneath.center());
    pass(RESTED, cx);
    assert!(
        !is_open(cx),
        "a click beside it closes it and opens no form"
    );
    assert_eq!(bounds(cx, ids::NEW_SESSION_FORM), None);

    click_on(cx, beneath.center());
    pass(RESTED, cx);
    assert!(
        bounds(cx, ids::NEW_SESSION_FORM).is_some(),
        "the row itself works"
    );
}

#[gpui_kit::test]
fn a_palette_that_leaves_hears_no_key_and_turns_from_where_it_is(cx: &mut TestAppContext) {
    let Desk { shell, cx, .. } = desk(cx);
    let rest = where_it_rests(cx);
    let stood = clicks_the_island(cx);
    pass(RESTED, cx);
    clicks_beside(cx, rest);
    pass(3, cx);
    cx.update(|window, cx| window.input("currency", cx));
    frame(cx);
    press(cx, "enter");
    pass(RESTED, cx);
    assert!(!is_open(cx));
    let view = cockpit(&shell, cx).read_with(cx, |cockpit, _| cockpit.view());
    assert_eq!(
        view,
        CenterView::Home,
        "Enter opened nothing on its way out"
    );

    clicks_the_island(cx);
    pass(HALF_WAY, cx);
    let before = sheet(cx).expect("it is growing");
    assert!(before.top() > rest.top() && before.top() < stood.top());
    clicks_beside(cx, rest);
    let turned = sheet(cx).expect("it turns");
    let jump = (turned.top() - before.top()).abs();
    assert!(
        jump < px(60.),
        "it goes on from where it is: {before:?} {turned:?}"
    );
    pass(1, cx);
    let sinks = sheet(cx).expect("it is on its way back");
    assert!(sinks.top() >= turned.top());
}
