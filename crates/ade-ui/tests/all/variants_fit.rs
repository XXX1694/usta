use ade_core::QueueStep;
use ade_ui::ids;
use ade_words as say;
use gpui_kit::base::test_support::texts;
use gpui_kit::{TestAppContext, px, size};

use crate::support::keys::press;
use crate::support::pointer::{bounds, click_on};
use crate::support::tried::{Tried, WIDTHS};
use crate::support::wakeups::{UNTIL_IT_STANDS, pass};

#[gpui_kit::test]
fn the_last_column_ends_where_the_lines_of_the_rows_end(cx: &mut TestAppContext) {
    let mut tried = Tried::so_many(3);
    tried.goes(&[QueueStep::Done; 3]).is_judged();
    let (shell, cx) = tried.opens(cx);
    tried.compares(&shell, cx);
    for width in WIDTHS {
        cx.simulate_resize(size(px(width), px(900.)));
        pass(UNTIL_IT_STANDS, cx);
        let row = bounds(cx, ids::variant_row("picture")).unwrap();
        let last = bounds(cx, ids::variant_picture(3)).unwrap();
        assert!(
            last.right() <= row.right() + px(0.5),
            "{width}: {last:?} in {row:?}"
        );
    }
}

#[gpui_kit::test]
fn a_difference_names_the_variant_whose_folder_is_gone(cx: &mut TestAppContext) {
    let mut tried = Tried::so_many(2);
    tried.goes(&[QueueStep::Done; 2]).is_judged();
    let (shell, cx) = tried.opens(cx);
    tried.compares(&shell, cx);
    let pair = bounds(cx, ids::VARIANTS_PAIR).unwrap().center();
    click_on(cx, pair);
    pass(UNTIL_IT_STANDS, cx);
    press(cx, "down");
    press(cx, "enter");
    pass(UNTIL_IT_STANDS, cx);
    let told = cx.update(|window, _| {
        let drawn = texts(window).into_iter();
        let told: Vec<String> = drawn.map(|it| it.text().to_owned()).collect();
        told
    });
    assert!(
        told.contains(&say::variants::folder_of_is_gone(1)),
        "{told:?}"
    );
}
