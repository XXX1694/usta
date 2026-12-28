use ade_core::Glass;
use ade_ui::desk::{self, Behind, StandIn};
use ade_ui::look::{self, ActiveLook as _};
use ade_ui::{Shell, ids, prefs};
use gpui_kit::test::TestWindowExt as _;
use gpui_kit::{
    Background, Bounds, Entity, Hsla, Pixels, Point, TestAppContext, VisualTestContext, point, px,
    size, white,
};

use crate::support::pointer::{bounds, ground_on_top};
use crate::support::wakeups::{nudge, pass};
use crate::support::{cockpit, feed, frame, open, open_session, world};

const EDGE: f32 = 8.;
const GAP: f32 = 8.;
const GAP_TIGHT: f32 = 4.;
const UNTIL_IT_RESTS: usize = 90;
const AT_REST: usize = 120;

fn session(cx: &mut TestAppContext) -> (Entity<Shell>, &mut VisualTestContext) {
    let (shell, cx) = open(cx, None);
    cx.update(|_, cx| look::wear(look::usual(), false, cx));
    let (_, running, _, events) = world();
    feed(&shell, cx, events);
    open_session(&shell, cx, running.id);
    (shell, cx)
}

fn sized(wide: f32, high: f32, cx: &mut VisualTestContext) {
    cx.simulate_resize(size(px(wide), px(high)));
    for _ in 0..4 {
        frame(cx);
    }
}

fn island(cx: &mut VisualTestContext, id: &'static str) -> Bounds<Pixels> {
    bounds(cx, id).unwrap_or_else(|| panic!("{id} is not in the window"))
}

fn painted_at(cx: &mut VisualTestContext, at: Point<Pixels>) -> Vec<Background> {
    cx.update(|window, _| {
        let at = at.scale(window.scale_factor());
        let quads = window.painted_quads().into_iter();
        let under = quads.filter(|quad| quad.bounds.contains(&at));
        let grounds = under.map(|quad| quad.background);
        grounds.filter(|ground| !ground.is_transparent()).collect()
    })
}

fn stand_on(desk: StandIn, cx: &mut VisualTestContext) {
    cx.update(|_, cx| desk::change(cx, |stands| stands.behind = Behind::Shown(desk)));
    frame(cx);
}

#[gpui_kit::test]
fn three_islands_lie_eight_from_the_window_and_eight_apart(cx: &mut TestAppContext) {
    let (_, cx) = session(cx);
    sized(1440., 900., cx);
    let side = island(cx, ids::ISLAND_SIDEBAR);
    let centre = island(cx, ids::ISLAND_CENTRE);
    let panel = island(cx, ids::ISLAND_PANEL);
    assert_eq!((side.left(), side.top()), (px(EDGE), px(EDGE)));
    assert_eq!(centre.left() - side.right(), px(GAP));
    assert_eq!(panel.left() - centre.right(), px(GAP));
    assert_eq!(panel.right(), px(1440. - EDGE));
    assert_eq!((centre.top(), panel.top()), (px(EDGE), px(EDGE)));
    assert_eq!(
        (side.bottom(), centre.bottom()),
        (panel.bottom(), panel.bottom())
    );
    let bar = island(cx, ids::BAR);
    assert_eq!(
        bar.top() - panel.bottom(),
        px(GAP),
        "the bar keeps the same gap"
    );
    assert_eq!((bar.left(), bar.right()), (px(0.), px(1440.)));
}

#[gpui_kit::test]
fn a_narrow_window_keeps_the_edge_and_halves_the_gap(cx: &mut TestAppContext) {
    let (shell, cx) = session(cx);
    sized(880., 640., cx);
    let fit = cockpit(&shell, cx).read_with(cx, |cockpit, _| cockpit.fit());
    assert!(!fit.sidebar && fit.panel);
    cx.update(|window, _| assert!(window.try_find(ids::ISLAND_SIDEBAR).is_none()));
    let centre = island(cx, ids::ISLAND_CENTRE);
    let panel = island(cx, ids::ISLAND_PANEL);
    assert_eq!((centre.left(), panel.right()), (px(EDGE), px(880. - EDGE)));
    assert_eq!(panel.left() - centre.right(), px(GAP_TIGHT));
    let bar = island(cx, ids::BAR);
    assert_eq!(bar.top() - panel.bottom(), px(GAP_TIGHT));
}

#[gpui_kit::test]
fn the_window_is_a_wash_over_the_desk_and_a_plain_field_without_glass(cx: &mut TestAppContext) {
    let (_, cx) = session(cx);
    sized(1440., 900., cx);
    let beside_the_islands = point(px(EDGE / 2.), px(450.));
    let glass = cx.update(|_, cx| cx.look().glass);
    assert!(!cx.update(|_, cx| desk::of(cx).shows_through()));
    assert_eq!(
        ground_on_top(cx, beside_the_islands),
        Some(glass.field.into()),
        "a window with nothing behind it paints its field"
    );

    stand_on(StandIn::White, cx);
    let glass = cx.update(|_, cx| cx.look().glass);
    let laid: Vec<Background> = [white(), glass.window].map(Background::from).to_vec();
    assert_eq!(painted_at(cx, beside_the_islands), laid);
    assert!(glass.window.a < 1.0, "the wash lets the desk through");

    let side = island(cx, ids::ISLAND_SIDEBAR);
    let centre = island(cx, ids::ISLAND_CENTRE);
    let fills = |cx: &mut VisualTestContext, of: Bounds<Pixels>| {
        let just_inside = point(of.left() + px(2.), of.top() + of.size.height / 2.);
        painted_at(cx, just_inside)
    };
    assert!(fills(cx, side).contains(&Background::from(glass.chrome)));
    assert!(fills(cx, centre).contains(&Background::from(glass.pane)));
    assert!(glass.chrome.a < glass.pane.a && glass.pane.a < 1.0);

    cx.update(|_, cx| prefs::change(cx, |prefs| prefs.glass = Glass::Clear));
    frame(cx);
    let clear: Hsla = cx.update(|_, cx| cx.look().glass.window);
    assert!(clear.a < glass.window.a, "the clear stop is thinner");
    assert_eq!(ground_on_top(cx, beside_the_islands), Some(clear.into()));

    cx.update(|_, cx| prefs::change(cx, |prefs| prefs.glass = Glass::Off));
    frame(cx);
    assert_eq!(
        ground_on_top(cx, beside_the_islands),
        Some(glass.field.into()),
        "switched off, the window is opaque again"
    );
}

#[gpui_kit::test]
fn reduce_transparency_and_more_contrast_are_followed(cx: &mut TestAppContext) {
    let (_, cx) = session(cx);
    sized(1440., 900., cx);
    stand_on(StandIn::Black, cx);
    let beside_the_islands = point(px(EDGE / 2.), px(450.));
    let usual = cx.update(|_, cx| cx.look().glass);
    cx.update(|_, cx| desk::change(cx, |desk| desk.eyes.more_contrast = true));
    frame(cx);
    let firm = cx.update(|_, cx| cx.look().glass);
    assert!(firm.pane.a > usual.pane.a && firm.hair.a > usual.hair.a);
    assert_eq!(
        ground_on_top(cx, beside_the_islands),
        Some(firm.window.into())
    );
    cx.update(|_, cx| desk::change(cx, |desk| desk.eyes.less_clear = true));
    frame(cx);
    assert_eq!(
        ground_on_top(cx, beside_the_islands),
        Some(firm.field.into()),
        "with Reduce transparency nothing shows through"
    );
}

#[gpui_kit::test]
fn the_settings_offer_the_three_stops_of_the_glass(cx: &mut TestAppContext) {
    let (shell, cx) = session(cx);
    cockpit(&shell, cx).update(cx, |cockpit, cx| cockpit.show_settings(cx));
    frame(cx);
    cx.update(|window, _| assert!(window.try_find(ids::SETTINGS_GLASS).is_some()));
    assert_eq!(cx.update(|_, cx| prefs::read(cx).glass), Glass::Tinted);
}

#[gpui_kit::test]
fn a_glass_window_at_rest_asks_for_no_frames(cx: &mut TestAppContext) {
    let (_, cx) = open(cx, None);
    cx.update(|_, cx| look::wear(look::usual(), false, cx));
    stand_on(StandIn::Picture, cx);
    sized(1440., 900., cx);
    pass(UNTIL_IT_RESTS, cx);
    let asked: usize = (0..AT_REST).map(|_| nudge(cx)).sum();
    assert_eq!(asked, 0, "glass that stands still is not drawn again");
}
