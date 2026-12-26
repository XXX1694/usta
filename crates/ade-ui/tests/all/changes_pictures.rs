use std::fs;

use ade_ui::ids;
use gpui_kit::TestAppContext;
use gpui_kit::test::TestWindowExt;

use crate::support::review::desk;
use crate::support::shelf::dot;
use crate::support::{open, wait_until};

#[gpui_kit::test]
fn a_changed_picture_is_shown_and_a_broken_one_is_told(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let desk = desk(&shell, cx);
    let picture = desk.repo.root.join("assets/receipt.png");
    let broken = desk.repo.root.join("assets/broken.png");
    fs::create_dir_all(picture.parent().unwrap()).unwrap();
    fs::write(&picture, dot()).unwrap();
    fs::write(&broken, b"\0\0 no picture").unwrap();
    desk.wait_for(cx, "both files", |view| view.files.len() == 2);
    wait_until(cx, "the picture", |cx| {
        cx.update(|window, _| {
            let shown = |path: &str| window.try_find(ids::changed_picture(path)).is_some();
            shown("assets/receipt.png") && !shown("assets/broken.png")
        })
    });
}
