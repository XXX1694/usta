use std::path::Path;

use ade_core::{Folder, QueueStep, time};
use ade_ui::ids;
use ade_words as say;
use gpui_kit::base::test_support::texts;
use gpui_kit::{ElementId, TestAppContext, px, size};

use crate::support::keys::press;
use crate::support::pointer::{bounds, click_on};
use crate::support::tried::{Tried, WIDTHS};
use crate::support::wakeups::{UNTIL_IT_STANDS, pass};
use crate::support::{frame, wait_until};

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

fn told_of_the_difference(tried: &Tried, cx: &mut TestAppContext) -> Vec<String> {
    let (shell, cx) = tried.opens(cx);
    tried.compares(&shell, cx);
    let pair = bounds(cx, ids::VARIANTS_PAIR).unwrap().center();
    click_on(cx, pair);
    pass(UNTIL_IT_STANDS, cx);
    press(cx, "down");
    press(cx, "enter");
    let shown = ElementId::from(ids::VARIANTS_DIFF);
    let mut told = Vec::new();
    wait_until(cx, "the difference to be told", |cx| {
        frame(cx);
        told = cx.update(|window, _| {
            let drawn = texts(window).into_iter();
            let drawn = drawn.filter(|it| it.path().contains(&shown));
            drawn.map(|it| it.text().to_owned()).collect()
        });
        !told.is_empty()
    });
    told
}

fn two_done(folders: [Option<&Path>; 2]) -> Tried {
    let mut tried = Tried::so_many(2);
    tried.goes(&[QueueStep::Done; 2]).is_judged();
    let each = tried.sessions.iter_mut().zip(folders).zip(1..);
    for ((session, folder), slot) in each {
        session.slot = folder.map(|_| slot);
        session.project_root = folder.unwrap_or(Path::new("/work")).to_owned();
    }
    tried
}

#[gpui_kit::test]
fn a_difference_names_the_variant_whose_folder_is_gone(cx: &mut TestAppContext) {
    let here = tempfile::tempdir().unwrap();
    let gone = here.path().join("gone");
    let tried = two_done([Some(here.path()), Some(&gone)]);
    let told = told_of_the_difference(&tried, cx);
    assert_eq!(told, [say::variants::folder_of_is_gone(2)]);
}

#[gpui_kit::test]
fn a_variant_that_got_no_worktree_is_not_said_to_have_lost_it(cx: &mut TestAppContext) {
    let here = tempfile::tempdir().unwrap();
    let mut tried = two_done([Some(here.path()), None]);
    let told = told_of_the_difference(&tried, cx);
    assert_eq!(told, [say::variants::has_no_worktree(2)]);
    tried.group.variants[1].folder = Folder::Gone(time::now());
    let told = told_of_the_difference(&tried, cx);
    assert_eq!(told, [say::variants::folder_of_is_gone(2)]);
}

#[gpui_kit::test]
fn a_difference_that_git_cannot_read_is_told_in_words(cx: &mut TestAppContext) {
    cx.executor().allow_parking();
    let folders = [(); 2].map(|()| tempfile::tempdir().unwrap());
    let tried = two_done([Some(folders[0].path()), Some(folders[1].path())]);
    let told = told_of_the_difference(&tried, cx);
    assert_eq!(told, [say::variants::diff_not_read()]);
}
