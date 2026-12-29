use ade_core::AgentStatus;
use ade_ui::look::ActiveLook as _;
use ade_ui::{Shell, ids};
use gpui_kit::component::ActiveTheme as _;
use gpui_kit::test::TestWindowExt as _;
use gpui_kit::{Entity, Focusable as _, TestAppContext, VisualTestContext, point, px};

use crate::composer_island::{
    asks, cx_reduces_motion, desk, island, laid_in, leaves_the_field, on_glass,
};
use crate::support::agent::permission;
use crate::support::frame;
use crate::support::pointer::click_on;
use crate::support::shelf::chat;
use crate::support::wakeups::let_cards_rest;

const INTO_THE_MARGIN: f32 = 20.;
const ABOVE_THE_RIM: f32 = 3.;

fn keyboard_in_the_box(shell: &Entity<Shell>, cx: &mut VisualTestContext) -> bool {
    let shell = shell.clone();
    cx.update(|window, cx| {
        let composer = shell.read(cx).session().read(cx).composer().clone();
        composer.read(cx).focus_handle(cx).is_focused(window)
    })
}

#[gpui_kit::test]
fn a_click_anywhere_on_the_island_gives_the_keyboard_to_the_box(cx: &mut TestAppContext) {
    let desk = desk(AgentStatus::Working, cx);
    let field = island(desk.cx, ids::ISLAND_COMPOSER);
    let words = island(desk.cx, ids::COMPOSER);
    let left_margin = point(field.left() + px(INTO_THE_MARGIN), field.center().y);
    let right_margin = point(field.right() - px(INTO_THE_MARGIN), field.center().y);
    let lower_rim = point(words.center().x, field.bottom() - px(ABOVE_THE_RIM));
    assert!(left_margin.x < words.left() && right_margin.x > words.right());
    assert!(lower_rim.y > words.bottom());
    for spot in [left_margin, right_margin, lower_rim, words.center()] {
        leaves_the_field(desk.cx);
        assert!(!keyboard_in_the_box(&desk.shell, desk.cx));
        click_on(desk.cx, spot);
        assert!(keyboard_in_the_box(&desk.shell, desk.cx), "{spot:?}");
    }
}

#[gpui_kit::test]
fn under_a_question_a_click_beside_the_box_gives_it_the_keyboard_and_one_on_an_answer_does_not(
    cx: &mut TestAppContext,
) {
    let mut desk = desk(AgentStatus::Working, cx);
    cx_reduces_motion(desk.cx);
    let card = asks(&mut desk, true);
    let_cards_rest(desk.cx);
    leaves_the_field(desk.cx);
    let answer = island(desk.cx, ids::question_option(card, 1));
    click_on(desk.cx, answer.center());
    assert!(!keyboard_in_the_box(&desk.shell, desk.cx));
    let picks = desk
        .shell
        .read_with(desk.cx, |shell, cx| shell.session().read(cx).picks(card));
    let picks: Vec<usize> = picks.expect("several").indices().collect();
    assert_eq!(picks, [1], "the click picked the answer");

    let field = island(desk.cx, ids::ISLAND_COMPOSER);
    let words = island(desk.cx, ids::COMPOSER);
    click_on(
        desk.cx,
        point(field.left() + px(INTO_THE_MARGIN), words.center().y),
    );
    assert!(keyboard_in_the_box(&desk.shell, desk.cx));
}

#[gpui_kit::test]
fn under_a_request_the_keyboard_in_the_box_is_one_hairline_of_the_accent(cx: &mut TestAppContext) {
    let chat = chat(cx);
    cx_reduces_motion(chat.cx);
    on_glass(chat.cx);
    permission(&chat.shell, chat.id, chat.cx);
    let_cards_rest(chat.cx);
    let (glass, ring, ink) = chat.cx.update(|_, cx| {
        let theme = cx.theme();
        (cx.look().glass, theme.ring, theme.foreground)
    });
    leaves_the_field(chat.cx);
    let field = island(chat.cx, ids::ISLAND_COMPOSER);
    assert_eq!(
        laid_in(chat.cx, field),
        (vec![glass.chrome], vec![glass.hair])
    );
    chat.cx.update(|window, cx| window.click(ids::COMPOSER, cx));
    frame(chat.cx);
    assert!(keyboard_in_the_box(&chat.shell, chat.cx));
    let field = island(chat.cx, ids::ISLAND_COMPOSER);
    assert_eq!(laid_in(chat.cx, field), (vec![glass.chrome], vec![ring]));
    assert_ne!(ring, ink, "never the colour of the ink");
}

#[gpui_kit::test]
fn the_box_on_its_island_draws_no_line_of_its_own(cx: &mut TestAppContext) {
    let desk = desk(AgentStatus::Working, cx);
    on_glass(desk.cx);
    desk.cx.update(|window, cx| window.click(ids::COMPOSER, cx));
    frame(desk.cx);
    assert!(keyboard_in_the_box(&desk.shell, desk.cx));
    let words = island(desk.cx, ids::COMPOSER);
    let (_, lines) = laid_in(desk.cx, words);
    assert_eq!(lines, vec![], "the hairline of the island is the only one");
    let field = island(desk.cx, ids::ISLAND_COMPOSER);
    let across = desk.cx.update(|window, _| {
        let scale = window.scale_factor();
        let (field, words) = (field.scale(scale), words.scale(scale));
        let quads = window.painted_quads().into_iter();
        let lined = quads.filter(|quad| {
            let is_inside =
                quad.bounds.top() > field.top() && quad.bounds.bottom() <= field.bottom();
            let is_as_wide = (quad.bounds.size.width.0 - words.size.width.0).abs() < 2.;
            is_inside && is_as_wide && quad.border_widths.top.0 > 0.
        });
        lined.count()
    });
    assert_eq!(across, 0, "no line across the column of the text");
}
