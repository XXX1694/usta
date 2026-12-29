use ade_core::TaskSession;
use ade_ui::cockpit::{CenterView, Cockpit};
use ade_ui::ids;
use ade_ui::look::{self, ActiveLook as _};
use gpui_kit::component::{ActiveTheme as _, WindowExt as _};
use gpui_kit::test::TestWindowExt as _;
use gpui_kit::{Bounds, Entity, Pixels, Role, TestAppContext, VisualTestContext, px, size};

use crate::composer_island::{laid_in, on_glass};
use crate::support::island::{EDGE, GAP, GAP_TIGHT};
use crate::support::keys::{bind, has_focus, press};
use crate::support::pointer::{bounds, click_on};
use crate::support::wakeups::pass;
use crate::support::{feed, frame, open, world};

const RESTED: usize = 30;
const WIDE: f32 = 640.;
const HIGH: f32 = 56.;
const MOST_STOPS: usize = 60;
const SAYS: &str = "Search, run a command or tell an agent";
const TASK: &str = "Add a dark mode to the settings";
const DRAFT: &str = "A long task that took a while to write";

struct Desk<'a> {
    cockpit: Entity<Cockpit>,
    ready: TaskSession,
    cx: &'a mut VisualTestContext,
}

fn desk(cx: &mut TestAppContext) -> Desk<'_> {
    let (shell, cx) = open(cx, None);
    cx.update(|_, cx| look::wear(look::usual(), false, cx));
    cx.simulate_resize(size(px(1440.), px(900.)));
    let (_, _, ready, events) = world();
    feed(&shell, cx, events);
    let cockpit = bind(&shell, cx);
    pass(RESTED, cx);
    Desk { cockpit, ready, cx }
}

fn stands(cx: &mut VisualTestContext, id: &'static str) -> Bounds<Pixels> {
    assert!(is_there(cx, id), "{id} is not seen in the window");
    bounds(cx, id).unwrap_or_default()
}

fn is_there(cx: &mut VisualTestContext, id: &'static str) -> bool {
    cx.update(|window, _| window.try_find(id).is_some_and(|found| found.visible()))
}

fn is_open(cx: &mut VisualTestContext) -> bool {
    cx.update(|window, cx| window.has_active_dialog(cx))
}

fn onto_the_island(cx: &mut VisualTestContext) -> usize {
    for stops in 0..MOST_STOPS {
        if has_focus(cx, ids::HOME_COMMAND) {
            return stops;
        }
        press(cx, "tab");
    }
    panic!("Tab never comes to the command island");
}

fn sessions(cockpit: &Entity<Cockpit>, cx: &mut VisualTestContext) -> usize {
    cockpit.read_with(cx, |cockpit, _| cockpit.state().sessions().len())
}

fn task_of_the_form(cx: &mut VisualTestContext) -> String {
    cx.update(|window, _| {
        let fields = window.within(ids::NEW_SESSION_FORM).elements();
        let mut written = fields.iter().filter_map(|field| field.value());
        let written = written.find(|written| !written.is_empty());
        written.unwrap_or_default().to_owned()
    })
}

fn makes_the_text_larger(cx: &mut VisualTestContext) {
    for _ in 0..3 {
        press(cx, "cmd-=");
    }
}

#[gpui_kit::test]
fn the_command_island_lies_under_the_lanes_as_one_flat_sheet_of_chrome(cx: &mut TestAppContext) {
    let Desk { cx, .. } = desk(cx);
    on_glass(cx);
    let island = stands(cx, ids::HOME_COMMAND);
    let lanes = stands(cx, ids::HOME_SCROLL);
    let centre = stands(cx, ids::ISLAND_CENTRE);
    assert_eq!(island.size, size(px(WIDE), px(HIGH)));
    let off_the_middle = island.center().x - lanes.center().x;
    assert!(off_the_middle.abs() < px(1.), "centred on the lanes");
    assert_eq!(island.top() - lanes.bottom(), px(GAP), "a gap under them");
    assert_eq!(island.bottom(), centre.bottom(), "at the foot of Home");
    let send = stands(cx, ids::HOME_COMMAND_SEND);
    assert!(island.contains(&send.origin) && send.right() < island.right());

    let glass = cx.update(|_, cx| cx.look().glass);
    assert_eq!(
        laid_in(cx, island),
        (vec![glass.chrome], vec![glass.hair]),
        "one fill of chrome glass and one hairline"
    );
    cx.update(|window, _| {
        let found = window.find(ids::HOME_COMMAND);
        assert_eq!(found.role(), Some(Role::Button));
        assert_eq!(found.label(), Some(SAYS));
    });
    assert_eq!(pass(RESTED, cx), 0, "at rest it asks for no frame");

    cx.simulate_resize(size(px(880.), px(640.)));
    pass(RESTED, cx);
    let (island, lanes) = (stands(cx, ids::HOME_COMMAND), stands(cx, ids::HOME_SCROLL));
    assert!(island.left() >= lanes.left() && island.right() <= lanes.right());
    assert!(island.size.width <= px(WIDE) && island.size.height == px(HIGH));
    assert_eq!(island.top() - lanes.bottom(), px(GAP_TIGHT));
    assert!(island.bottom() <= px(640. - EDGE));
}

#[gpui_kit::test]
fn the_island_is_reached_by_tab_after_what_waits_and_a_key_opens_it(cx: &mut TestAppContext) {
    let Desk { cockpit, ready, cx } = desk(cx);
    assert!(
        !has_focus(cx, ids::HOME_COMMAND),
        "Home begins with what waits"
    );
    assert!(onto_the_island(cx) > 0);

    let ring = cx.update(|_, cx| cx.theme().ring);
    let island = stands(cx, ids::HOME_COMMAND);
    let (_, edges) = laid_in(cx, island);
    assert_eq!(edges, vec![ring], "one hairline of the accent says so");

    press(cx, "enter");
    assert!(is_open(cx) && is_there(cx, ids::PALETTE));
    press(cx, "escape");
    assert!(!is_open(cx));
    assert!(
        has_focus(cx, ids::HOME_COMMAND),
        "the keyboard is back on it"
    );

    press(cx, "c");
    assert!(
        is_open(cx),
        "a letter on the island is the first of a search"
    );
    cx.update(|window, cx| window.input("urrency", cx));
    frame(cx);
    press(cx, "enter");
    let shown = cockpit.read_with(cx, |cockpit, _| (cockpit.view(), cockpit.shown_session()));
    assert_eq!(shown, (CenterView::Session, Some(ready.id)));
}

#[gpui_kit::test]
fn the_send_of_the_island_and_the_words_of_the_palette_lead_to_a_new_session(
    cx: &mut TestAppContext,
) {
    let Desk { cockpit, cx, .. } = desk(cx);
    let before = sessions(&cockpit, cx);

    let send = stands(cx, ids::HOME_COMMAND_SEND);
    click_on(cx, send.center());
    assert!(
        is_there(cx, ids::NEW_SESSION_FORM),
        "the form of a new session"
    );
    assert!(!is_there(cx, ids::PALETTE), "and not the palette as well");
    assert_eq!(task_of_the_form(cx), "");
    press(cx, "escape");
    pass(RESTED, cx);
    assert!(!is_open(cx));

    press(cx, "cmd-k");
    assert!(!is_there(cx, ids::PALETTE_TELL), "nothing is written yet");
    cx.update(|window, cx| window.input(TASK, cx));
    frame(cx);
    assert!(is_there(cx, ids::PALETTE_TELL));
    press(cx, "cmd-enter");
    pass(RESTED, cx);
    assert!(!is_there(cx, ids::PALETTE));
    assert!(is_there(cx, ids::NEW_SESSION_FORM));
    assert_eq!(task_of_the_form(cx), TASK, "the words wait in the form");
    assert_eq!(sessions(&cockpit, cx), before, "nothing went to an agent");
    press(cx, "escape");
    pass(RESTED, cx);

    press(cx, "cmd-k");
    cx.update(|window, cx| window.input(TASK, cx));
    frame(cx);
    let door = stands(cx, ids::PALETTE_TELL);
    click_on(cx, door.center());
    pass(RESTED, cx);
    assert!(is_there(cx, ids::NEW_SESSION_FORM) && !is_there(cx, ids::PALETTE));
    assert_eq!(task_of_the_form(cx), TASK);
    assert_eq!(sessions(&cockpit, cx), before);
}

#[gpui_kit::test]
fn the_island_and_its_palette_keep_inside_the_smallest_window_with_the_largest_text(
    cx: &mut TestAppContext,
) {
    let Desk { cx, .. } = desk(cx);
    cx.simulate_resize(size(px(880.), px(640.)));
    makes_the_text_larger(cx);
    pass(RESTED, cx);
    let (island, lanes) = (stands(cx, ids::HOME_COMMAND), stands(cx, ids::HOME_SCROLL));
    assert!(island.left() >= lanes.left() && island.right() <= lanes.right());
    assert!(island.bottom() <= px(640. - EDGE), "{island:?}");
    let send = stands(cx, ids::HOME_COMMAND_SEND);
    assert!(island.contains(&send.origin) && send.right() < island.right());

    press(cx, "cmd-k");
    pass(RESTED, cx);
    let whole = stands(cx, ids::PALETTE);
    assert!(whole.top() >= px(EDGE) && whole.bottom() <= px(640. - EDGE));
    assert!(
        whole.size.height > px(320.),
        "the list is as long as it may be"
    );
    cx.update(|window, cx| window.input("a", cx));
    pass(RESTED, cx);
    let sheet = stands(cx, ids::PALETTE);
    assert!(sheet.left() >= px(24.) && sheet.right() <= px(856.));
    assert!(sheet.top() >= px(EDGE) && sheet.bottom() <= px(640. - EDGE));
    let door = stands(cx, ids::PALETTE_TELL);
    assert!(sheet.contains(&door.origin) && door.right() < sheet.right());
    assert!(door.bottom() < sheet.bottom(), "{door:?} in {sheet:?}");
}

#[gpui_kit::test]
fn enter_and_space_on_the_arrow_open_a_new_session_and_not_the_palette(cx: &mut TestAppContext) {
    let Desk { cx, .. } = desk(cx);
    onto_the_island(cx);
    press(cx, "tab");
    for key in ["enter", "space"] {
        press(cx, key);
        pass(RESTED, cx);
        assert!(is_there(cx, ids::NEW_SESSION_FORM), "{key} on the arrow");
        assert!(!is_there(cx, ids::PALETTE), "{key} is not for the island");
        press(cx, "escape");
        pass(RESTED, cx);
        assert!(!is_open(cx));
    }
}

#[gpui_kit::test]
fn the_words_of_the_palette_stand_after_a_task_that_was_left_in_the_form(cx: &mut TestAppContext) {
    let Desk { cx, .. } = desk(cx);
    press(cx, "cmd-n");
    pass(RESTED, cx);
    cx.update(|window, cx| window.input(DRAFT, cx));
    frame(cx);
    press(cx, "escape");
    pass(RESTED, cx);

    for _ in 0..2 {
        press(cx, "cmd-k");
        cx.update(|window, cx| window.input("bio", cx));
        frame(cx);
        press(cx, "cmd-enter");
        pass(RESTED, cx);
        let task = task_of_the_form(cx);
        assert_eq!(
            task,
            format!("{DRAFT}\n\nbio"),
            "nothing is lost, nothing twice"
        );
        press(cx, "escape");
        pass(RESTED, cx);
    }
}
