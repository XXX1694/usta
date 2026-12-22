#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use ade_ui::ids;
use gpui_kit::test::TestWindowExt;
use gpui_kit::{TestAppContext, px, size};

use support::repo::lines;
use support::review::{FILE, desk};
use support::settings::{choose, click};
use support::{frame, open, wait_until};

#[gpui_kit::test]
fn the_diff_can_be_read_side_by_side_and_a_file_can_be_put_aside(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let desk = desk(&shell, cx);
    let view = desk.edit(cx);
    let hunk = view.files[0].hunks[0].old_start;
    let panel = shell.read_with(cx, |shell, _| shell.panel().clone());

    click(ids::CHANGES_VIEW, cx);
    assert!(panel.read_with(cx, |panel, _| panel.shows_split()));
    cx.update(|window, _| {
        assert!(window.find(ids::diff_line(FILE, hunk, 0)).visible());
        assert!(window.find(ids::hunk_revert(FILE, hunk)).visible());
    });

    click(ids::viewed(FILE), cx);
    cx.update(|window, _| {
        assert!(window.find(ids::changed_file(FILE)).visible());
        assert!(window.try_find(ids::hunk_revert(FILE, hunk)).is_none());
    });
    click(ids::CHANGES_VIEW, cx);
    assert!(!panel.read_with(cx, |panel, _| panel.shows_split()));
}

#[gpui_kit::test]
fn a_file_is_discarded_from_its_menu_after_a_question(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let desk = desk(&shell, cx);
    desk.edit(cx);

    choose(ids::changed_file_menu(FILE), 2, cx);
    cx.update(|window, _| {
        assert_eq!(window.find(ids::QUESTION_ANSWER).focused(), Some(true));
    });
    for key in ["shift-tab", "enter"] {
        cx.update(|window, cx| window.press(key, cx));
        frame(cx);
    }
    cx.update(|window, _| assert!(window.try_find(ids::QUESTION_CANCEL).is_none()));
    assert!(
        desk.repo.read(FILE).contains("line two"),
        "Enter on Cancel keeps the file"
    );

    choose(ids::changed_file_menu(FILE), 2, cx);
    cx.update(|window, cx| window.press("enter", cx));
    desk.wait_for(cx, "the file to be discarded", |view| view.files.is_empty());

    assert_eq!(desk.repo.read(FILE), lines(30));
    assert!(desk.said(cx).starts_with("Undone"), "{}", desk.said(cx));
}

#[gpui_kit::test]
fn a_long_folder_gives_way_to_the_name_and_the_controls_of_a_file(cx: &mut TestAppContext) {
    const DEEP: &str = "packages/checkout/src/features/payment/presentation/widgets/total.rs";
    let (shell, cx) = open(cx, None);
    let desk = desk(&shell, cx);
    desk.repo.write(DEEP, "one\n");
    desk.wait_for(cx, "the new file to show", |view| {
        view.files.iter().any(|file| file.path == DEEP)
    });
    for (width, height) in [(1440., 900.), (1000., 700.), (880., 640.)] {
        cx.simulate_resize(size(px(width), px(height)));
        frame(cx);
        frame(cx);
        cx.update(|window, _| {
            let row = window.find(ids::changed_file(DEEP)).bounds();
            let name = window.find(ids::changed_file_name(DEEP)).bounds();
            let viewed = window.find(ids::viewed(DEEP)).bounds();
            let menu = window.find(ids::changed_file_menu(DEEP)).bounds();
            assert!(name.right() <= viewed.left(), "at {width}");
            assert!(viewed.right() <= menu.left(), "at {width}");
            assert!(menu.right() <= row.right(), "at {width}");
        });
    }
}

#[gpui_kit::test]
fn a_file_marked_viewed_opens_again_when_it_changes(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let desk = desk(&shell, cx);
    let view = desk.edit(cx);
    let first = view.files[0].hunks[0].old_start;
    cx.update(|window, _| assert!(window.find(ids::hunk_revert(FILE, first)).visible()));

    click(ids::viewed(FILE), cx);
    cx.update(|window, _| assert!(window.try_find(ids::hunk_revert(FILE, first)).is_none()));

    let again = desk.repo.read(FILE).replace("line 14\n", "line fourteen\n");
    desk.repo.write(FILE, &again);
    desk.wait_for(cx, "the later edit to show", |view| {
        view.files.first().is_some_and(|file| file.hunks.len() == 3)
    });
    frame(cx);
    cx.update(|window, _| assert!(window.find(ids::hunk_revert(FILE, first)).visible()));
}

#[gpui_kit::test]
fn undoing_the_only_hunk_of_a_new_file_asks_before_the_file_goes(cx: &mut TestAppContext) {
    const FRESH: &str = "src/fresh.txt";
    let (shell, cx) = open(cx, None);
    let desk = desk(&shell, cx);
    desk.repo.write(FRESH, "one\ntwo\n");
    let view = desk.wait_for(cx, "the new file to show", |view| {
        view.files.iter().any(|file| file.path == FRESH)
    });
    let fresh = view.files.iter().find(|file| file.path == FRESH).unwrap();

    click(ids::hunk_revert(FRESH, fresh.hunks[0].old_start), cx);
    frame(cx);
    assert_eq!(desk.repo.read(FRESH), "one\ntwo\n");

    cx.update(|window, cx| window.press("enter", cx));
    wait_until(cx, "the file to be discarded", |cx| {
        frame(cx);
        !desk.repo.root.join(FRESH).exists()
    });
    assert!(desk.said(cx).starts_with("Undone"), "{}", desk.said(cx));
}
