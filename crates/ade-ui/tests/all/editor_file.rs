use std::fs;
use std::os::unix::fs::PermissionsExt as _;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use ade_files::Why;
use ade_ui::editor;
use ade_ui::editor::disk::{Disk, Shut};
use ade_ui::editor::document::Document;
use ade_ui::editor::reasons::Reason;
use gpui_kit::component::Root;
use gpui_kit::component::input::Editor;
use gpui_kit::{
    AppContext as _, Context, Entity, IntoElement, ParentElement as _, Render, Styled as _,
    TestAppContext, VisualTestContext, Window, div,
};
use tempfile::TempDir;

use crate::support::fields::have_the_keys_of_a_mac;
use crate::support::frame;

pub const FIRST: &str = "one\ntwo\nthree\nfour\nfive\n";
const A_PAUSE: Duration = Duration::from_millis(600);

struct Page {
    document: Entity<Document>,
}

impl Render for Page {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let field = self.document.read(cx).field().map(Editor::new);
        div().size_full().children(field)
    }
}

pub struct Desk<'a> {
    pub room: TempDir,
    pub disk: Arc<Disk>,
    pub cx: &'a mut VisualTestContext,
}

impl<'a> Desk<'a> {
    pub fn new(cx: &'a mut TestAppContext) -> Self {
        cx.update(gpui_kit::init);
        cx.update(have_the_keys_of_a_mac);
        cx.update(editor::prepare);
        let room = tempfile::tempdir().unwrap();
        fs::create_dir(room.path().join("project")).unwrap();
        let disk = Arc::new(Disk::at(&room.path().join("data")));
        cx.executor().allow_parking();
        let cx = cx.add_empty_window();
        Self { room, disk, cx }
    }

    pub fn path(&self, name: &str) -> PathBuf {
        self.room.path().join("project").join(name)
    }

    pub fn file(&self, name: &str, bytes: impl AsRef<[u8]>) -> PathBuf {
        let path = self.path(name);
        fs::write(&path, bytes).unwrap();
        path
    }

    pub fn drafts(&self) -> usize {
        let folder = self.room.path().join("data").join("drafts");
        let files = fs::read_dir(folder).into_iter().flatten().flatten();
        let texts = files.filter(|file| {
            let held = fs::read(file.path()).unwrap_or_default();
            held.windows(4).any(|part| part == b"mine")
        });
        texts.count()
    }

    pub fn open(&mut self, name: &str) -> Entity<Document> {
        let (path, disk) = (self.path(name), Arc::clone(&self.disk));
        let document = self.cx.update(|window, cx| {
            let document = cx.new(|cx| Document::open(&path, disk, window, cx));
            let page = cx.new(|_| Page {
                document: document.clone(),
            });
            window.replace_root(cx, |window, cx| Root::new(page, window, cx));
            document
        });
        frame(self.cx);
        document
    }

    pub fn types(&mut self, document: &Entity<Document>, before: &str, text: &str) {
        let text = text.to_owned();
        self.cx.update(|window, cx| {
            let field = document.read(cx).field().unwrap().clone();
            field.update(cx, |field, cx| {
                let at = field.text().to_string().find(before).unwrap();
                field.set_selected_range(at..at, cx);
                field.insert(text, window, cx);
            });
        });
    }

    pub fn saves(&mut self, document: &Entity<Document>) {
        self.cx.update(|window, cx| {
            document.update(cx, |document, cx| document.save(window, cx));
        });
    }

    pub fn passes(&mut self, time: Duration) {
        self.cx.executor().advance_clock(time);
        frame(self.cx);
    }

    pub fn text(&self, document: &Entity<Document>) -> String {
        document.read_with(self.cx, |document, cx| {
            document.field().unwrap().read(cx).text().to_string()
        })
    }

    pub fn is_edited(&self, document: &Entity<Document>) -> bool {
        document.read_with(self.cx, |document, _| document.is_edited())
    }

    pub fn reasons(&self, document: &Entity<Document>) -> Vec<Reason> {
        document.read_with(self.cx, |document, _| document.reasons())
    }
}

#[gpui_kit::test]
fn what_is_typed_is_saved_and_the_file_keeps_its_form(cx: &mut TestAppContext) {
    let mut desk = Desk::new(cx);
    let path = desk.file("total.txt", "\u{feff}one\r\ntwo\r\n");
    let document = desk.open("total.txt");
    assert!(!desk.is_edited(&document));
    desk.types(&document, "two", "mine\n");
    frame(desk.cx);
    assert!(desk.is_edited(&document));
    desk.saves(&document);
    frame(desk.cx);
    assert!(!desk.is_edited(&document));
    let written = fs::read_to_string(&path).unwrap();
    assert_eq!(written, "\u{feff}one\r\nmine\r\ntwo\r\n");
}

#[gpui_kit::test]
fn letters_typed_during_a_save_stay_unsaved_until_the_next_one(cx: &mut TestAppContext) {
    let mut desk = Desk::new(cx);
    let path = desk.file("total.txt", FIRST);
    let document = desk.open("total.txt");
    desk.types(&document, "two", "mine\n");
    desk.saves(&document);
    desk.types(&document, "five", "later\n");
    frame(desk.cx);
    let first = FIRST.replace("two", "mine\ntwo");
    assert_eq!(fs::read_to_string(&path).unwrap(), first);
    assert!(desk.is_edited(&document));
    desk.saves(&document);
    desk.types(&document, "one", "last\n");
    desk.saves(&document);
    frame(desk.cx);
    let whole = format!("last\n{}", first.replace("five", "later\nfive"));
    assert_eq!(
        fs::read_to_string(&path).unwrap(),
        whole,
        "asked twice, saved twice"
    );
    assert_eq!(desk.text(&document), whole);
    assert!(!desk.is_edited(&document));
}

#[gpui_kit::test]
fn an_edit_of_the_agent_elsewhere_is_joined_when_the_person_saves(cx: &mut TestAppContext) {
    let mut desk = Desk::new(cx);
    let path = desk.file("total.txt", FIRST);
    let document = desk.open("total.txt");
    desk.types(&document, "five", "mine\n");
    fs::write(&path, FIRST.replace("one", "zero\none")).unwrap();
    desk.saves(&document);
    frame(desk.cx);
    let whole = "zero\none\ntwo\nthree\nfour\nmine\nfive\n";
    assert_eq!(fs::read_to_string(&path).unwrap(), whole);
    assert_eq!(desk.text(&document), whole);
    assert!(!desk.is_edited(&document));
    assert_eq!(desk.reasons(&document), [Reason::Joined(1)], "it is told");
    let cursor = document.read_with(desk.cx, |document, cx| {
        document.field().unwrap().read(cx).cursor()
    });
    assert_eq!(&whole[cursor..], "five\n", "the cursor stays at its word");
}

#[gpui_kit::test]
fn the_same_lines_changed_by_both_are_not_written(cx: &mut TestAppContext) {
    let mut desk = Desk::new(cx);
    let path = desk.file("total.txt", FIRST);
    let document = desk.open("total.txt");
    desk.types(&document, "two", "mine ");
    let his = FIRST.replace("two", "his two");
    fs::write(&path, &his).unwrap();
    desk.saves(&document);
    frame(desk.cx);
    assert_eq!(fs::read_to_string(&path).unwrap(), his);
    assert_eq!(
        desk.text(&document),
        FIRST.replace("two", "mine two"),
        "the text of the person is as it was"
    );
    assert_eq!(desk.reasons(&document), [Reason::ChooseFirst(1)]);
}

#[gpui_kit::test]
fn a_file_that_is_gone_is_created_again_only_when_asked_once_more(cx: &mut TestAppContext) {
    let mut desk = Desk::new(cx);
    let path = desk.file("total.txt", FIRST);
    let document = desk.open("total.txt");
    desk.types(&document, "two", "mine\n");
    fs::remove_file(&path).unwrap();
    desk.saves(&document);
    frame(desk.cx);
    assert!(!path.exists());
    assert_eq!(desk.reasons(&document), [Reason::Gone]);
    desk.saves(&document);
    frame(desk.cx);
    let written = fs::read_to_string(&path).unwrap();
    assert_eq!(written, FIRST.replace("two", "mine\ntwo"));
    assert!(desk.reasons(&document).is_empty());
}

#[gpui_kit::test]
fn an_unsaved_text_waits_for_the_next_opening(cx: &mut TestAppContext) {
    let mut desk = Desk::new(cx);
    let path = desk.file("total.txt", FIRST);
    let document = desk.open("total.txt");
    desk.types(&document, "two", "mine\n");
    frame(desk.cx);
    assert_eq!(desk.drafts(), 0, "not before a pause");
    desk.passes(A_PAUSE);
    assert_eq!(desk.drafts(), 1);
    drop(document);
    fs::write(&path, FIRST.replace("five", "five\nhis")).unwrap();
    let again = desk.open("total.txt");
    let whole = "one\nmine\ntwo\nthree\nfour\nfive\nhis\n";
    assert_eq!(desk.text(&again), whole);
    let told = [Reason::LeftUnsaved, Reason::Joined(1)];
    assert_eq!(desk.reasons(&again), told);
    desk.saves(&again);
    frame(desk.cx);
    assert_eq!(fs::read_to_string(&path).unwrap(), whole);
    assert_eq!(desk.reasons(&again), [Reason::Joined(1)]);
    assert_eq!(desk.drafts(), 0, "what is saved needs no copy");
}

#[gpui_kit::test]
fn a_discarded_text_gives_way_to_the_file_and_can_be_undone(cx: &mut TestAppContext) {
    let mut desk = Desk::new(cx);
    desk.file("total.txt", FIRST);
    let document = desk.open("total.txt");
    desk.types(&document, "two", "mine\n");
    desk.passes(A_PAUSE);
    desk.cx.update(|window, cx| {
        document.update(cx, |document, cx| document.discard(window, cx));
    });
    frame(desk.cx);
    assert_eq!(desk.text(&document), FIRST);
    assert!(!desk.is_edited(&document));
    assert_eq!(desk.drafts(), 0);
    desk.cx.update(|window, cx| {
        let field = document.read(cx).field().unwrap().clone();
        field.update(cx, |field, cx| field.focus(window, cx));
    });
    frame(desk.cx);
    desk.cx.simulate_keystrokes("cmd-z");
    frame(desk.cx);
    assert_eq!(desk.text(&document), FIRST.replace("two", "mine\ntwo"));
    assert!(desk.is_edited(&document));
}

#[gpui_kit::test]
fn an_unsaved_private_text_is_nowhere_on_the_disk(cx: &mut TestAppContext) {
    let mut desk = Desk::new(cx);
    desk.file(".env", "KEY=1\n");
    let document = desk.open(".env");
    let asks =
        |desk: &Desk<'_>| document.read_with(desk.cx, |document, _| document.would_be_lost());
    assert_eq!(desk.reasons(&document), [Reason::Private]);
    assert!(!asks(&desk));
    desk.types(&document, "KEY", "mine=2\n");
    desk.passes(A_PAUSE);
    assert!(asks(&desk));
    assert_eq!(desk.drafts(), 0);
}

#[gpui_kit::test]
fn what_cannot_be_edited_says_why(cx: &mut TestAppContext) {
    let mut desk = Desk::new(cx);
    let path = desk.file("locked.txt", FIRST);
    fs::set_permissions(&path, fs::Permissions::from_mode(0o444)).unwrap();
    let locked = desk.open("locked.txt");
    let reasons = desk.reasons(&locked);
    assert_eq!(reasons, [Reason::OnlyRead(Why::NoPermission)]);
    desk.file("total.bin", [0_u8, 1, 2, 0, 0, 3].repeat(64));
    let binary = desk.open("total.bin");
    assert_eq!(desk.reasons(&binary), [Reason::NotText]);
    let nowhere = desk.open("nowhere.txt");
    nowhere.read_with(desk.cx, |document, _| {
        assert_eq!(document.shut(), Some(&Shut::NotThere));
    });
}
