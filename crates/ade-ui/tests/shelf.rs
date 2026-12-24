#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::path::{Path, PathBuf};
use std::time::Duration;

use ade_core::enclosed::enclose;
use ade_core::{AgentStatus, BusEvent, SessionId, TraceKind, TracePayload};
use ade_ui::carried::{Came, offer, taken};
use ade_ui::{Shell, ids};
use gpui_kit::test::TestWindowExt;
use gpui_kit::{
    ClipboardItem, Entity, Image, ImageFormat, TestAppContext, VisualTestContext, px, size,
};

use support::agent::{ready, settle, status, write, written};
use support::pointer::drop_on;
use support::wakeups::{UNTIL_IT_STANDS, pass};
use support::{agent_screen, frame, open, use_fake_agent, wait_until};

struct Chat<'a> {
    folder: tempfile::TempDir,
    shell: Entity<Shell>,
    id: SessionId,
    cx: &'a mut VisualTestContext,
}

fn chat(cx: &mut TestAppContext) -> Chat<'_> {
    let folder = tempfile::tempdir().unwrap();
    let (shell, cx) = open(cx, None);
    cx.simulate_resize(size(px(1440.), px(900.)));
    use_fake_agent(&shell, folder.path(), cx);
    let (_, id) = ready(&shell, folder.path(), cx);
    Chat {
        folder,
        shell,
        id,
        cx,
    }
}

fn dot() -> Vec<u8> {
    let mut png = std::io::Cursor::new(Vec::new());
    image::RgbImage::from_pixel(8, 4, image::Rgb([200, 40, 40]))
        .write_to(&mut png, image::ImageFormat::Png)
        .unwrap();
    png.into_inner()
}

fn attached(shell: &Entity<Shell>, id: SessionId, cx: &mut VisualTestContext) -> Vec<PathBuf> {
    shell.read_with(cx, |shell, cx| shell.session().read(cx).attached(id))
}

impl Chat<'_> {
    fn attached(&mut self) -> Vec<PathBuf> {
        attached(&self.shell, self.id, self.cx)
    }

    fn picture(&self, name: &str) -> PathBuf {
        let path = self.folder.path().join(name);
        std::fs::write(&path, dot()).unwrap();
        path
    }

    fn drops(&mut self, files: Vec<PathBuf>) {
        drop_on(self.cx, ids::COMPOSER, files);
        pass(UNTIL_IT_STANDS, self.cx);
    }

    fn comes(&mut self) -> PathBuf {
        let (shell, id) = (self.shell.clone(), self.id);
        wait_until(self.cx, "the picture to come", |cx| {
            !attached(&shell, id, cx).is_empty()
        });
        self.attached().remove(0)
    }
}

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

fn gift(chat: &mut Chat<'_>) -> (PathBuf, tokio::sync::mpsc::UnboundedSender<Came>) {
    let folder = chat.folder.path().join("inbox");
    std::fs::create_dir_all(&folder).unwrap();
    offer(folder.clone());
    chat.drops(vec![folder.clone()]);
    let (known, sender) = taken().expect("the chat takes it");
    assert_eq!(known, folder);
    (folder, sender)
}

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
