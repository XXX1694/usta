use std::io::Read as _;
use std::os::unix::fs::PermissionsExt as _;
use std::os::unix::process::ExitStatusExt as _;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::Once;
use std::time::{Duration, Instant};

use ade_ui::carried::{
    Board, Came, DOOR, Failed, LIMIT, fetch, paste_from, read_with, words_to_paste,
};
use ade_ui::ids;
use gpui_kit::component::input::Paste;
use gpui_kit::test::TestWindowExt;
use gpui_kit::{TestAppContext, VisualTestContext};
use objc2::rc::Retained;
use objc2::{ClassType, define_class, msg_send};
use objc2_app_kit::NSPasteboard;
use objc2_foundation::{NSArray, NSData, NSObject, NSString};

use crate::support::agent::{settle, write, written};
use crate::support::shelf::{Chat, chat, dot, gift};
use crate::support::wait_until;

const HOLDS: &str = "USTA_TEST_HOLDS_A_BOARD";
const READY: &str = "USTA_TEST_SAYS_READY_IN";
const READER: &str = env!("CARGO_BIN_EXE_ade-ui");
const PNG: &str = "public.png";
const SEVERAL: [&str; 3] = [PNG, "public.jpeg", "com.compuserve.gif"];
const WORDS: &str = "public.utf8-plain-text";
const MACOS_ALONE_WOULD_WAIT: Duration = Duration::from_secs(60);
const HANGS_FOR: Duration = Duration::from_secs(120);

define_class!(
    #[unsafe(super(NSObject))]
    struct Hangs;

    impl Hangs {
        #[unsafe(method(pasteboard:provideDataForType:))]
        fn hands_over(&self, _: &NSPasteboard, _: &NSString) {
            std::thread::sleep(HANGS_FOR);
        }
    }
);

struct Hung(Child);

impl Drop for Hung {
    fn drop(&mut self) {
        self.0.kill().ok();
        self.0.wait().ok();
    }
}

fn macos_knows_the_reader() {
    static KNOWN: Once = Once::new();
    KNOWN.call_once(|| {
        let first = Command::new(READER).arg(DOOR).output().unwrap();
        assert!(!first.status.success(), "it was asked for nothing");
        read_with(PathBuf::from(READER));
    });
}

fn own_board() -> Retained<NSPasteboard> {
    macos_knows_the_reader();
    let board = NSPasteboard::pasteboardWithUniqueName();
    board.clearContents();
    board
}

fn puts(board: &NSPasteboard, kind: &str, bytes: &[u8]) {
    let kind = NSString::from_str(kind);
    assert!(board.setData_forType(Some(&NSData::with_bytes(bytes)), &kind));
}

fn hung_board(home: &Path) -> (Hung, Retained<NSPasteboard>) {
    let board = own_board();
    let before = board.changeCount();
    let ready = home.join("ready");
    let app = Command::new(std::env::current_exe().unwrap())
        .args([
            "--exact",
            "pasteboard::an_app_that_promised_a_picture_and_hangs",
        ])
        .env(HOLDS, board.name().to_string())
        .env(READY, &ready)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .unwrap();
    let app = Hung(app);
    let begun = Instant::now();
    let promised = NSArray::from_retained_slice(&SEVERAL.map(NSString::from_str));
    let has_promised =
        || board.changeCount() != before && board.availableTypeFromArray(&promised).is_some();
    while !(ready.exists() && has_promised()) {
        assert!(begun.elapsed() < HANGS_FOR / 2, "it never began");
        std::thread::sleep(Duration::from_millis(10));
    }
    (app, board)
}

fn on(board: &NSPasteboard, home: &Path) -> Board {
    Board {
        name: board.name().to_string(),
        written: board.changeCount(),
        folder: home.join("inbox"),
    }
}

#[test]
fn an_app_that_promised_a_picture_and_hangs() {
    let Ok(name) = std::env::var(HOLDS) else {
        return;
    };
    let board = NSPasteboard::pasteboardWithName(&NSString::from_str(&name));
    let owner: Retained<Hangs> = unsafe { msg_send![Hangs::class(), new] };
    let kinds = NSArray::from_retained_slice(&SEVERAL.map(NSString::from_str));
    unsafe { board.declareTypes_owner(&kinds, Some(&owner)) };
    std::fs::write(std::env::var_os(READY).unwrap(), "").unwrap();
    std::thread::sleep(HANGS_FOR);
}

#[test]
fn a_picture_is_read_by_a_process_beside_usta() {
    let home = tempfile::tempdir().unwrap();
    let board = own_board();
    puts(&board, PNG, &dot());
    let asked = on(&board, home.path());
    let file = fetch(&asked).unwrap();
    assert_eq!(file, asked.folder.join("picture.png"));
    assert_eq!(std::fs::read(&file).unwrap(), dot());
    let mode = |path: &Path| path.metadata().unwrap().permissions().mode() & 0o777;
    assert_eq!((mode(&asked.folder), mode(&file)), (0o700, 0o600));

    puts_other_words(&board);
    assert_eq!(fetch(&asked), Err(Failed::NotCome), "it was copied over");
    let asked = on(&board, home.path());
    assert_eq!(fetch(&asked), Err(Failed::NotCome), "no picture there");
}

fn puts_other_words(board: &NSPasteboard) {
    board.clearContents();
    puts(board, WORDS, b"words");
}

#[test]
fn an_app_that_hangs_is_given_up_after_the_limit() {
    let home = tempfile::tempdir().unwrap();
    let (_app, board) = hung_board(home.path());
    let asked = on(&board, home.path());
    let begun = Instant::now();
    assert_eq!(fetch(&asked), Err(Failed::Silent));
    assert!(begun.elapsed() >= LIMIT);
    assert!(begun.elapsed() < HANGS_FOR / 4, "{:?}", begun.elapsed());
    assert!(!asked.folder.exists());
}

#[test]
fn a_reader_nobody_waits_for_ends_by_itself() {
    let home = tempfile::tempdir().unwrap();
    let (_app, board) = hung_board(home.path());
    let asked = on(&board, home.path());
    let mut reader = Command::new(READER)
        .args([DOOR, &asked.name, &asked.written.to_string()])
        .arg(&asked.folder)
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let mut said = [0_u8; 6];
    let mut told = reader.stdout.take().unwrap();
    told.read_exact(&mut said).unwrap();
    assert_eq!(&said, b"reads\n");
    let begun = Instant::now();
    let ended = reader.wait().unwrap();
    let left = begun.elapsed();
    let (asked, now) = (asked.written, board.changeCount());
    assert_eq!(
        ended.signal(),
        Some(libc::SIGALRM),
        "{ended:?} after {left:?}, asked for {asked}, the pasteboard is at {now}"
    );
    assert!(left < MACOS_ALONE_WOULD_WAIT, "{left:?}");
}

fn says(chat: &mut Chat<'_>, words: &str) {
    let spoken = |cx: &mut VisualTestContext| {
        cx.update(|window, _| {
            let found = window.try_find(ids::piece(1));
            found.and_then(|found| found.label().map(str::to_owned))
        })
    };
    wait_until(chat.cx, words, |cx| {
        spoken(cx).is_some_and(|said| said.contains(words))
    });
}

#[gpui_kit::test]
fn a_pasted_picture_comes_through_the_reader(cx: &mut TestAppContext) {
    let mut chat = chat(cx);
    let board = own_board();
    puts(&board, PNG, &dot());
    let name = board.name().to_string();
    chat.cx.update(|_, cx| paste_from(name, cx));
    write(chat.cx, "what is it?", "cmd-v");
    let file = chat.comes();
    assert_eq!(std::fs::read(&file).unwrap(), dot());
    assert_eq!(written(&chat.shell, chat.cx), "what is it?");
}

#[gpui_kit::test]
fn an_app_that_hangs_is_named_where_the_picture_was_to_stand(cx: &mut TestAppContext) {
    let mut chat = chat(cx);
    let home = tempfile::tempdir().unwrap();
    let (_app, board) = hung_board(home.path());
    let name = board.name().to_string();
    chat.cx.update(|_, cx| paste_from(name, cx));
    let begun = Instant::now();
    let words = chat.cx.update(|_, cx| words_to_paste(cx));
    assert_eq!(words, None);
    assert!(begun.elapsed() < LIMIT, "the picture was not asked for");
    write(chat.cx, "look", "");
    chat.cx.update(|window, cx| {
        for _ in 0..5 {
            window.dispatch_action(Box::new(Paste), cx);
        }
    });
    says(&mut chat, "The other app didn't answer");
    let second = chat
        .cx
        .update(|window, _| window.try_find(ids::piece(2)).is_some());
    assert!(!second, "a key that is held reads once");
    assert!(chat.attached().is_empty());
    assert_eq!(written(&chat.shell, chat.cx), "look");
}

#[gpui_kit::test]
fn a_dropped_picture_of_an_app_that_hangs_says_the_same(cx: &mut TestAppContext) {
    let mut chat = chat(cx);
    let home = tempfile::tempdir().unwrap();
    let (_app, board) = hung_board(home.path());
    let (_, sender) = gift(&mut chat);
    sender.send(Came::OnBoard(on(&board, home.path()))).unwrap();
    drop(sender);
    settle(chat.cx);
    says(&mut chat, "The other app didn't answer");
}
