#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::time::Duration;

use ade_core::enclosed::enclose;
use ade_core::{BusEvent, TraceKind, TracePayload};
use ade_ui::carried::Came;
use ade_ui::ids;
use gpui_kit::test::TestWindowExt;
use gpui_kit::{ClipboardItem, Image, ImageFormat, TestAppContext, VisualTestContext};

use support::agent::{settle, write, written};
use support::shelf::{attached, chat, dot, gift};
use support::{agent_screen, frame, wait_until};

#[gpui_kit::test]
fn a_message_goes_by_itself_when_its_picture_is_here(cx: &mut TestAppContext) {
    for leaves in [false, true] {
        let mut chat = chat(cx);
        let (folder, sender) = gift(&mut chat);
        assert!(chat.attached().is_empty());
        write(chat.cx, "look", "enter");
        assert_eq!(written(&chat.shell, chat.cx), "look", "it waits");
        let screen = agent_screen(&chat.shell, chat.id, chat.cx);
        assert!(!screen.contains("look"));
        let cockpit = support::cockpit(&chat.shell, chat.cx);
        if leaves {
            cockpit.update(chat.cx, |cockpit, cx| cockpit.show_home(cx));
        }
        chat.cx.executor().advance_clock(Duration::from_secs(5));
        frame(chat.cx);

        let photo = folder.join("IMG 1.png");
        std::fs::write(&photo, dot()).unwrap();
        sender.send(Came::File(photo)).unwrap();
        let (shell, id) = (chat.shell.clone(), chat.id);
        wait_until(chat.cx, "the message to arrive", |cx| {
            settle(cx);
            let screen = agent_screen(&shell, id, cx);
            screen.contains("look") && screen.contains("IMG 1.png\" ")
        });
        assert!(chat.attached().is_empty());
        assert_eq!(written(&chat.shell, chat.cx), "");
    }
}

#[gpui_kit::test]
fn a_word_written_after_enter_takes_the_message_back(cx: &mut TestAppContext) {
    let mut chat = chat(cx);
    let (folder, sender) = gift(&mut chat);
    write(chat.cx, "look", "enter");
    chat.cx.update(|window, cx| window.input(" here", cx));
    let photo = folder.join("IMG 1.png");
    std::fs::write(&photo, dot()).unwrap();
    sender.send(Came::File(photo.clone())).unwrap();
    assert_eq!(chat.comes(), photo);
    settle(chat.cx);
    assert_eq!(written(&chat.shell, chat.cx), "look here");
    assert_eq!(chat.attached(), [photo]);
}

#[gpui_kit::test]
fn a_message_waits_for_all_of_its_pictures(cx: &mut TestAppContext) {
    let mut chat = chat(cx);
    let (folder, sender) = gift(&mut chat);
    sender.send(Came::Promised(3)).unwrap();
    write(chat.cx, "look", "enter");
    let files = ["one.png", "two.png", "three.png"].map(|name| folder.join(name));
    for file in &files {
        assert_eq!(
            written(&chat.shell, chat.cx),
            "look",
            "not without {file:?}"
        );
        std::fs::write(file, dot()).unwrap();
        sender.send(Came::File(file.clone())).unwrap();
        settle(chat.cx);
    }
    let (shell, id) = (chat.shell.clone(), chat.id);
    wait_until(chat.cx, "the message to arrive", |cx| {
        settle(cx);
        let screen = agent_screen(&shell, id, cx);
        ["one.png", "two.png", "three.png"]
            .iter()
            .all(|name| screen.contains(name))
    });
    assert_eq!(written(&chat.shell, chat.cx), "");
}

#[gpui_kit::test]
fn a_picture_taken_off_takes_the_promise_with_it(cx: &mut TestAppContext) {
    let mut chat = chat(cx);
    let (_, _sender) = gift(&mut chat);
    write(chat.cx, "look", "enter");
    chat.cx.update(|window, cx| {
        window.hover(ids::piece(1), cx);
        window.click(ids::piece_remove(1), cx);
    });
    settle(chat.cx);
    let image = Image::from_bytes(ImageFormat::Png, dot());
    chat.cx
        .update(|_, cx| cx.write_to_clipboard(ClipboardItem::new_image(&image)));
    write(chat.cx, "", "cmd-v");
    chat.comes();
    settle(chat.cx);
    assert_eq!(chat.attached().len(), 1, "nobody sent it");
    assert_eq!(written(&chat.shell, chat.cx), "look");
}

#[gpui_kit::test]
fn an_earlier_message_does_not_push_a_picture_out(cx: &mut TestAppContext) {
    let mut chat = chat(cx);
    let said = support::trace(
        &support::cockpit(&chat.shell, chat.cx).read_with(chat.cx, |cockpit, _| {
            ade_core::TaskSession::clone(cockpit.state().session(chat.id).unwrap())
        }),
        TraceKind::Prompt,
        "before",
    )
    .with_payload(TracePayload::Text {
        text: enclose("before", ["old.png"]),
    });
    support::feed(
        &chat.shell,
        chat.cx,
        vec![BusEvent::Trace(std::sync::Arc::new(said))],
    );
    let (folder, sender) = gift(&mut chat);
    chat.cx.simulate_keystrokes("up");
    assert_eq!(written(&chat.shell, chat.cx), "", "it is still coming");
    let photo = folder.join("photo.png");
    std::fs::write(&photo, dot()).unwrap();
    sender.send(Came::File(photo.clone())).unwrap();
    assert_eq!(chat.comes(), photo);
    chat.cx.simulate_keystrokes("backspace backspace");
    settle(chat.cx);

    write(chat.cx, "", "up");
    assert_eq!(written(&chat.shell, chat.cx), "before");
    let old = chat.folder.path().join("old.png");
    assert_eq!(chat.attached(), std::slice::from_ref(&old));
    let new = chat.picture("new.png");
    chat.drops(vec![new.clone()]);
    chat.cx.simulate_keystrokes("up");
    settle(chat.cx);
    assert_eq!(chat.attached(), [old, new], "his own file stays");
}

#[gpui_kit::test]
fn one_promise_that_is_not_kept_does_not_cost_the_others(cx: &mut TestAppContext) {
    let mut chat = chat(cx);
    let (folder, sender) = gift(&mut chat);
    let files = ["one.png", "two.png"].map(|name| folder.join(name));
    sender.send(Came::Promised(3)).unwrap();
    sender.send(Came::Nothing).unwrap();
    for file in &files {
        std::fs::write(file, dot()).unwrap();
        sender.send(Came::File(file.clone())).unwrap();
    }
    drop(sender);
    chat.comes();
    let (shell, id) = (chat.shell.clone(), chat.id);
    wait_until(chat.cx, "the second one", |cx| {
        attached(&shell, id, cx) == files
    });
}

#[gpui_kit::test]
fn a_picture_that_never_comes_says_so_and_lets_the_message_go(cx: &mut TestAppContext) {
    let mut chat = chat(cx);
    let (_, sender) = gift(&mut chat);
    sender.send(Came::Nothing).unwrap();
    drop(sender);
    settle(chat.cx);
    let spoken = |cx: &mut VisualTestContext| {
        cx.update(|window, _| {
            let found = window.try_find(ids::piece(1));
            found.and_then(|found| found.label().map(str::to_owned))
        })
    };
    wait_until(chat.cx, "the tile to say it", |cx| {
        spoken(cx).is_some_and(|said| said.contains("Didn't arrive"))
    });
    write(chat.cx, "never mind", "enter");
    let (shell, id) = (chat.shell.clone(), chat.id);
    wait_until(chat.cx, "the message to arrive", |cx| {
        agent_screen(&shell, id, cx).contains("never mind")
    });
}

#[gpui_kit::test]
fn a_comment_sent_over_waits_for_its_own_enter(cx: &mut TestAppContext) {
    let mut chat = chat(cx);
    let (folder, sender) = gift(&mut chat);
    write(chat.cx, "look", "enter");
    let id = chat.id;
    support::cockpit(&chat.shell, chat.cx).update(chat.cx, |cockpit, cx| {
        cockpit.offer_draft(id, "@src/lib.rs:4 rename this".to_owned(), cx);
    });
    let photo = folder.join("photo.png");
    std::fs::write(&photo, dot()).unwrap();
    sender.send(Came::File(photo)).unwrap();
    chat.comes();
    settle(chat.cx);
    assert_eq!(
        written(&chat.shell, chat.cx),
        "look\n@src/lib.rs:4 rename this"
    );
}

#[gpui_kit::test]
fn a_picture_nobody_can_read_holds_the_message_and_says_why(cx: &mut TestAppContext) {
    let mut chat = chat(cx);
    let (folder, sender) = gift(&mut chat);
    write(chat.cx, "look", "enter");
    let broken = folder.join("IMG 1.heic");
    std::fs::write(&broken, "no picture").unwrap();
    sender.send(Came::File(broken)).unwrap();
    wait_until(chat.cx, "the tile to say it", |cx| {
        cx.update(|window, _| {
            let found = window.try_find(ids::piece(1));
            found.is_some_and(|found| {
                let said = found.label().unwrap_or_default();
                said.contains("can't read it") && said.contains("Not sent")
            })
        })
    });
    settle(chat.cx);
    assert_eq!(written(&chat.shell, chat.cx), "look");
}
