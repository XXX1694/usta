#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::path::{Path, PathBuf};

use ade_core::AgentStatus;
use ade_core::enclosed::enclose;
use ade_ui::ids;
use gpui_kit::test::TestWindowExt;
use gpui_kit::{ClipboardItem, Image, ImageFormat, TestAppContext, VisualTestContext};

use support::agent::{settle, status, write, written};
use support::shelf::{chat, dot};
use support::wakeups::{UNTIL_IT_STANDS, pass};
use support::{agent_screen, frame, wait_until};

#[gpui_kit::test]
fn a_message_goes_with_its_files_and_the_shelf_is_empty_again(cx: &mut TestAppContext) {
    let mut chat = chat(cx);
    let shot = chat.picture("my shot.png");
    chat.drops(vec![shot]);
    write(chat.cx, "look", "enter");
    let (shell, id) = (chat.shell.clone(), chat.id);
    wait_until(chat.cx, "the message to arrive", |cx| {
        let screen = agent_screen(&shell, id, cx);
        screen.contains("look") && screen.contains("@\"my shot.png\" ")
    });
    assert!(chat.attached().is_empty());
    assert_eq!(written(&chat.shell, chat.cx), "");
    pass(UNTIL_IT_STANDS, chat.cx);
    chat.cx
        .update(|window, _| assert!(window.try_find(ids::SHELF).is_none()));
}

#[gpui_kit::test]
fn files_alone_are_a_message_too_and_wait_in_the_queue(cx: &mut TestAppContext) {
    let mut chat = chat(cx);
    status(&chat.shell, chat.id, AgentStatus::Working, chat.cx);
    let shot = chat.picture("a.png");
    chat.drops(vec![shot]);
    chat.cx.update(|window, cx| window.press("enter", cx));
    settle(chat.cx);
    let queued = chat.shell.read_with(chat.cx, |shell, cx| {
        shell.session().read(cx).queued(chat.id)
    });
    assert_eq!(queued, [enclose("", ["a.png"])]);
}

#[gpui_kit::test]
fn the_keyboard_walks_the_shelf_and_takes_files_off(cx: &mut TestAppContext) {
    let mut chat = chat(cx);
    let files = ["a.png", "b.png", "c.png"].map(|name| chat.picture(name));
    chat.drops(files.to_vec());
    let press = |cx: &mut VisualTestContext, key: &str| {
        cx.simulate_keystrokes(key);
        frame(cx);
    };
    press(chat.cx, "backspace");
    assert_eq!(chat.attached().len(), 3, "the first press only goes there");
    press(chat.cx, "left");
    press(chat.cx, "backspace");
    assert_eq!(chat.attached(), [files[0].clone(), files[2].clone()]);
    press(chat.cx, "delete");
    assert_eq!(chat.attached(), [files[0].clone()]);
    chat.cx.update(|window, cx| window.input("here", cx));
    assert_eq!(written(&chat.shell, chat.cx), "here", "back in the words");
    press(chat.cx, "backspace");
    assert_eq!(written(&chat.shell, chat.cx), "her", "a letter, not a file");
    assert_eq!(chat.attached().len(), 1);
}

#[gpui_kit::test]
fn a_cross_takes_one_file_off(cx: &mut TestAppContext) {
    let mut chat = chat(cx);
    let files = ["a.png", "b.png"].map(|name| chat.picture(name));
    chat.drops(files.to_vec());
    chat.cx.update(|window, cx| {
        window.hover(ids::piece(1), cx);
        window.click(ids::piece_remove(1), cx);
    });
    frame(chat.cx);
    assert_eq!(chat.attached(), [files[1].clone()]);
    assert!(
        !chat
            .cx
            .update(|window, _| window.try_find(ids::SHOWN_LARGE).is_some()),
        "a cross opens nothing"
    );
}

#[gpui_kit::test]
fn a_picture_on_the_clipboard_is_pasted_as_a_file(cx: &mut TestAppContext) {
    let mut chat = chat(cx);
    let image = Image::from_bytes(ImageFormat::Png, dot());
    chat.cx
        .update(|_, cx| cx.write_to_clipboard(ClipboardItem::new_image(&image)));
    write(chat.cx, "what is it?", "cmd-v");
    let file = chat.comes();
    assert_eq!(std::fs::read(&file).unwrap(), dot());
    assert_eq!(written(&chat.shell, chat.cx), "what is it?");

    chat.cx
        .update(|_, cx| cx.write_to_clipboard(ClipboardItem::new_string(" words".to_owned())));
    write(chat.cx, "", "cmd-v");
    assert_eq!(written(&chat.shell, chat.cx), "what is it? words");
}

#[gpui_kit::test]
fn a_goal_takes_files_with_every_letter_of_their_names(cx: &mut TestAppContext) {
    let mut chat = chat(cx);
    let shot = chat.picture("Shot 10.15.02\u{202f}AM.png");
    chat.drops(vec![shot]);
    chat.cx.update(|window, cx| {
        let view = chat.shell.read(cx).session().clone();
        view.update(cx, |view, cx| view.toggle_goal_mode(window, cx));
    });
    frame(chat.cx);
    write(chat.cx, "it  stands still", "enter");
    let (condition, attached) = chat.shell.read_with(chat.cx, |shell, cx| {
        let view = shell.session().read(cx);
        let goal = view.shown_goal().map(|goal| goal.condition.clone());
        (goal, view.attached(chat.id))
    });
    assert_eq!(condition.as_deref(), Some("it stands still"));
    assert!(attached.is_empty());
    let (shell, id) = (chat.shell.clone(), chat.id);
    wait_until(chat.cx, "the goal to arrive", |cx| {
        let screen = agent_screen(&shell, id, cx);
        screen.contains("/goal it stands still @\"Shot 10.15.02") && !screen.contains("02 AM")
    });
}

#[gpui_kit::test]
fn a_file_with_a_quote_in_its_name_goes_under_another_one(cx: &mut TestAppContext) {
    let mut chat = chat(cx);
    let odd = chat.picture("my \"best\" shot.png");
    chat.drops(vec![odd.clone()]);
    let named = chat.comes();
    assert_eq!(named.file_name().unwrap(), "my 'best' shot.png");
    assert_eq!(std::fs::read(&named).unwrap(), dot());
    chat.drops(vec![odd]);
    settle(chat.cx);
    assert_eq!(chat.attached(), [named], "the same file is there once");
}

#[gpui_kit::test]
fn a_picture_opens_large_and_the_arrows_go_through_them(cx: &mut TestAppContext) {
    let mut chat = chat(cx);
    let files = ["a.png", "b.png"].map(|name| chat.picture(name));
    chat.drops(files.to_vec());
    chat.cx.update(|window, cx| window.click(ids::piece(1), cx));
    frame(chat.cx);
    let shown = |cx: &mut VisualTestContext| {
        cx.update(|window, _| {
            let found = window.try_find(ids::SHOWN_LARGE_PICTURE);
            found.and_then(|found| found.label().map(PathBuf::from))
        })
    };
    assert_eq!(shown(chat.cx).as_deref(), Some(Path::new(&files[0])));
    chat.cx.simulate_keystrokes("right right");
    frame(chat.cx);
    assert_eq!(shown(chat.cx).as_deref(), Some(Path::new(&files[1])));
    chat.cx.simulate_keystrokes("escape");
    pass(UNTIL_IT_STANDS, chat.cx);
    assert_eq!(shown(chat.cx), None);
    assert_eq!(chat.attached().len(), 2);
}
