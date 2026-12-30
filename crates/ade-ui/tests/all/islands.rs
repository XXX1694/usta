use ade_core::Glass;
use ade_ui::desk::{self, Behind, StandIn};
use ade_ui::look::{self, ActiveLook as _};
use ade_ui::{Shell, ids, prefs};
use gpui_kit::component::ActiveTheme as _;
use gpui_kit::test::TestWindowExt as _;
use gpui_kit::{
    Background, Bounds, Entity, Hsla, Modifiers, MouseButton, Pixels, Point, ScrollDelta,
    TestAppContext, VisualTestContext, point, px, size, white,
};

use crate::support::board::{label, says};
use crate::support::pointer::{bounds, ground_on_top};
use crate::support::settings::click;
use crate::support::wakeups::{nudge, pass};
use crate::support::{cockpit, feed, frame, open, open_session, world};

const EDGE: f32 = 8.;
const HEAD: f32 = 52.;
const GAP: f32 = 8.;
const GAP_TIGHT: f32 = 4.;
const UNTIL_IT_RESTS: usize = 90;
const AT_REST: usize = 120;
const FAR: usize = 40;
const STEP: f32 = 240.;
const BELOW: f32 = 160.;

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
fn two_islands_lie_under_the_strip_eight_from_the_window_and_eight_apart(cx: &mut TestAppContext) {
    let (_, cx) = session(cx);
    sized(1440., 900., cx);
    cx.update(|window, _| assert!(window.try_find(ids::SIDEBAR_GROUPS).is_none()));
    let strip = island(cx, ids::WINDOW_STRIP);
    let centre = island(cx, ids::ISLAND_CENTRE);
    let panel = island(cx, ids::ISLAND_PANEL);
    assert_eq!((strip.top(), strip.size.height), (px(0.), px(HEAD)));
    assert_eq!((strip.left(), strip.right()), (px(0.), px(1440.)));
    assert_eq!((centre.left(), centre.top()), (px(EDGE), px(HEAD)));
    assert_eq!(panel.left() - centre.right(), px(GAP));
    assert_eq!(panel.right(), px(1440. - EDGE));
    assert_eq!(
        panel.top(),
        px(HEAD),
        "the islands begin where the strip ends"
    );
    assert_eq!(centre.bottom(), panel.bottom());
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
    assert!(fit.panel, "the chat and the panel fit side by side at 880");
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

    let side = island(cx, ids::STRIP_PILLS);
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

fn glass_row_comes_in_sight(cx: &mut VisualTestContext) {
    for _ in 0..FAR {
        let is_in_sight = cx.update(|window, _| {
            let row = window.find(ids::SETTINGS_GLASS).bounds();
            row.bottom() + px(BELOW) < window.viewport_size().height
        });
        if is_in_sight {
            return;
        }
        cx.update(|window, cx| {
            let down = ScrollDelta::Pixels(point(px(0.), px(-STEP)));
            window.scroll(ids::SETTINGS_SCROLL, down, cx);
        });
        frame(cx);
    }
    panic!("the row of the glass never came in sight");
}

#[gpui_kit::test]
fn the_settings_switch_the_glass_off_through_their_own_control(cx: &mut TestAppContext) {
    let (shell, cx) = session(cx);
    sized(1440., 900., cx);
    stand_on(StandIn::White, cx);
    let beside_the_islands = point(px(EDGE / 2.), px(450.));
    let glass = cx.update(|_, cx| cx.look().glass);
    cockpit(&shell, cx).update(cx, |cockpit, cx| cockpit.show_settings(cx));
    frame(cx);
    glass_row_comes_in_sight(cx);
    assert_eq!(label(cx, ids::SETTINGS_GLASS).as_deref(), Some("Tinted"));
    assert!(!says(cx, "Clear"), "the stops are folded");
    click(ids::SETTINGS_GLASS, cx);
    for stop in ["Clear", "Tinted", "Off"] {
        assert!(says(cx, stop), "{stop} is offered");
    }
    for key in ["down", "down", "down", "enter"] {
        cx.update(|window, cx| window.press(key, cx));
        frame(cx);
    }
    assert_eq!(cx.update(|_, cx| prefs::read(cx).glass), Glass::Off);
    assert_eq!(label(cx, ids::SETTINGS_GLASS).as_deref(), Some("Off"));
    assert_eq!(
        ground_on_top(cx, beside_the_islands),
        Some(glass.field.into()),
        "the choice reached the window"
    );
}

#[gpui_kit::test]
fn a_full_screen_is_opaque_and_wears_the_inks_it_has_without_glass(cx: &mut TestAppContext) {
    let (_, cx) = session(cx);
    sized(1440., 900., cx);
    stand_on(StandIn::White, cx);
    let beside_the_islands = point(px(EDGE / 2.), px(450.));
    let glass = cx.update(|_, cx| cx.look().glass);
    let as_read = look::usual().ink;
    let on_glass = cx.update(|_, cx| cx.look().ink);
    assert_ne!(on_glass, as_read, "glass moves the pale inks");
    assert_eq!(
        ground_on_top(cx, beside_the_islands),
        Some(glass.window.into())
    );

    cx.update(|window, _| window.toggle_fullscreen());
    sized(1512., 982., cx);
    assert!(cx.update(|window, _| window.is_fullscreen()));
    assert_eq!(
        ground_on_top(cx, beside_the_islands),
        Some(glass.field.into()),
        "nothing is behind a full screen"
    );
    assert_eq!(cx.update(|_, cx| cx.look().ink), as_read);
    assert!(!cx.update(|_, cx| desk::of(cx).shows_through()));

    cx.update(|window, _| window.toggle_fullscreen());
    sized(1440., 900., cx);
    assert_eq!(
        ground_on_top(cx, beside_the_islands),
        Some(glass.window.into())
    );
    assert_eq!(cx.update(|_, cx| cx.look().ink), on_glass);
}

#[gpui_kit::test]
fn the_chosen_pill_of_the_strip_lies_on_a_plate_of_glass(cx: &mut TestAppContext) {
    let (_, cx) = session(cx);
    sized(1440., 900., cx);
    stand_on(StandIn::Picture, cx);
    pass(UNTIL_IT_RESTS, cx);
    let glass = cx.update(|_, cx| cx.look().glass);
    let opaque = cx.update(|_, cx| Background::from(cx.theme().list_hover));
    let chosen = island(cx, ids::STRIP_PLATE).center();
    let under = painted_at(cx, chosen);
    assert!(
        under.contains(&Background::from(glass.plate_lit)),
        "{under:?}"
    );
    assert!(!under.contains(&opaque), "a grey of the page is left");
    assert!(glass.plate_lit.a < 1.0 && glass.plate.a < glass.plate_lit.a);

    let home = island(cx, ids::STRIP_HOME).center();
    cx.simulate_mouse_move(home, None, Modifiers::default());
    pass(UNTIL_IT_RESTS, cx);
    let under = painted_at(cx, home);
    assert!(under.contains(&Background::from(glass.plate)), "{under:?}");
    assert!(!under.contains(&opaque));
}

#[gpui_kit::test]
#[should_panic(expected = "not implemented")]
fn the_bare_glass_of_the_strip_between_its_capsules_moves_the_window(cx: &mut TestAppContext) {
    let (_, cx) = session(cx);
    sized(1440., 900., cx);
    let strip = island(cx, ids::WINDOW_STRIP);
    assert_eq!((strip.top(), strip.size.height), (px(0.), px(HEAD)));
    assert_eq!(strip.size.width, px(1440.));
    let room = island(cx, ids::STRIP_ROOM);
    let at = point(room.right() - px(6.), px(HEAD / 2.));
    cx.simulate_mouse_down(at, MouseButton::Left, Modifiers::none());
    cx.simulate_mouse_move(
        at + point(px(6.), px(0.)),
        Some(MouseButton::Left),
        Modifiers::none(),
    );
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
