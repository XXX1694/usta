use std::fs;
use std::sync::Arc;
use std::time::Duration;

use ade_core::{AgentStatus, BusEvent, Project};
use ade_ui::cockpit::PanelTab;
use ade_ui::editor::desk::How;
use ade_ui::{ids, shortcuts};
use gpui_kit::TestAppContext;
use gpui_kit::component::WindowExt as _;
use gpui_kit::test::TestWindowExt as _;

use crate::files_tree::{SHOP, Yard, yard};
use crate::support::{feed, frame, open_session, session, wait_until};

const A_PAUSE: Duration = Duration::from_millis(700);

impl Yard<'_> {
    fn asks(&mut self) -> bool {
        self.cx.update(|window, cx| window.has_active_dialog(cx))
    }

    fn rests(&mut self) {
        self.cx.executor().advance_clock(A_PAUSE);
        frame(self.cx);
    }

    fn opens(&mut self, name: &str) {
        let path = self.path(name);
        self.cx.update(|window, cx| {
            self.page
                .update(cx, |page, cx| page.open(&path, How::ToStay, window, cx));
        });
        frame(self.cx);
        frame(self.cx);
    }

    pub fn text(&self) -> String {
        self.page.read_with(self.cx, |page, cx| {
            let front = page.front().unwrap().read(cx);
            front.field().unwrap().read(cx).text().to_string()
        })
    }

    fn leaves_unsaved(&mut self, name: &str) {
        self.opens(name);
        self.cx.simulate_input("mine ");
        self.rests();
        self.presses("cmd-w");
        assert!(self.tabs().is_empty() && !self.asks());
    }

    fn goes_to(&mut self, name: &str) {
        let path = self.path(name);
        self.cx
            .update(|window, cx| window.click(ids::file_row(&path), cx));
        self.rests();
        self.takes_the_keyboard();
        let (here, seen) = (self.here(), (self.rows(), self.tabs()));
        assert_eq!(here.as_deref(), Some(name), "after the click: {seen:?}");
    }

    fn renames(&mut self, name: &str) {
        let before = (self.here(), self.rows());
        self.presses("f2");
        let now = (self.here(), self.rows());
        assert!(
            self.named().is_some(),
            "no name to change: {before:?}, {now:?}"
        );
        self.presses("cmd-a");
        self.cx.simulate_input(name);
        frame(self.cx);
        self.presses("enter");
    }

    fn waits_for_the_file(&mut self, name: &str) {
        let path = self.path(name);
        wait_until(self.cx, "the file under its new name", |_| path.is_file());
        frame(self.cx);
        frame(self.cx);
    }

    fn makes(&mut self, name: &str) {
        self.cx.dispatch_action(shortcuts::NewCodeFile);
        frame(self.cx);
        frame(self.cx);
        self.cx.simulate_input(name);
        frame(self.cx);
        self.presses("enter");
    }
}

#[gpui_kit::test]
fn the_first_row_is_stood_on_as_soon_as_the_files_are_read(cx: &mut TestAppContext) {
    let mut yard = yard(cx, &SHOP);
    assert_eq!(yard.here().as_deref(), Some("lib"));
    yard.presses("right right");
    assert_eq!(yard.here().as_deref(), Some("basket"));
}

#[gpui_kit::test]
fn a_new_file_with_a_text_in_it_is_not_undone_without_a_question(cx: &mut TestAppContext) {
    let mut yard = yard(cx, &SHOP);
    yard.makes("rate.dart");
    let path = yard.path("lib/rate.dart");
    fs::write(&path, "an hour of work\n").unwrap();
    yard.takes_the_keyboard();
    yard.presses("cmd-z");
    assert!(yard.asks() && path.exists());
    yard.presses("enter");
    frame(yard.cx);
    assert!(!path.exists());
    assert_eq!(yard.told().as_deref(), Some("In the Trash: rate.dart"));
    yard.takes_the_keyboard();
    yard.presses("cmd-z");
    assert_eq!(fs::read_to_string(&path).unwrap(), "an hour of work\n");
}

#[gpui_kit::test]
fn an_empty_new_file_goes_with_a_word_and_comes_back(cx: &mut TestAppContext) {
    let mut yard = yard(cx, &SHOP);
    yard.makes("rate.dart");
    yard.takes_the_keyboard();
    yard.presses("cmd-z");
    assert!(!yard.asks() && !yard.path("lib/rate.dart").exists());
    assert_eq!(yard.told().as_deref(), Some("In the Trash: rate.dart"));
    yard.presses("cmd-z");
    assert!(yard.path("lib/rate.dart").exists());
}

#[gpui_kit::test]
fn a_deed_in_one_project_is_not_undone_from_another(cx: &mut TestAppContext) {
    let mut yard = yard(cx, &SHOP);
    yard.makes("rate.dart");
    let root = yard.room.path().canonicalize().unwrap().join("other");
    fs::create_dir_all(&root).unwrap();
    fs::write(root.join("notes.md"), "").unwrap();
    let project = Project::new("other", root.clone());
    let other = session(&project, "Notes", AgentStatus::Idle);
    let events = vec![
        BusEvent::Project(Arc::new(project)),
        BusEvent::Session(Arc::new(other.clone())),
    ];
    feed(&yard.shell, yard.cx, events);
    open_session(&yard.shell, yard.cx, other.id);
    let (cockpit, trees) = yard.shell.read_with(yard.cx, |shell, _| {
        (shell.cockpit().clone(), shell.trees().clone())
    });
    yard.cx.update(|window, cx| {
        trees.show(PanelTab::Files, &cockpit, window, cx);
    });
    wait_until(yard.cx, "the other folder", |cx| {
        yard.files.read_with(cx, |files, _| files.root() == root)
    });
    yard.takes_the_keyboard();
    yard.presses("cmd-z");
    frame(yard.cx);
    assert!(yard.path("lib/rate.dart").exists());
}

#[gpui_kit::test]
fn a_filter_is_cleared_by_the_key_that_clears_a_line(cx: &mut TestAppContext) {
    let mut yard = yard(cx, &SHOP);
    let before = yard.rows();
    yard.types("tot");
    yard.presses("cmd-backspace");
    assert!(yard.path("lib/basket/total.dart").exists());
    assert_eq!(yard.rows(), before);
    assert_eq!(yard.told(), None);
}

#[gpui_kit::test]
fn an_unsaved_text_goes_with_its_file_when_the_tab_is_closed(cx: &mut TestAppContext) {
    let mut yard = yard(cx, &SHOP);
    yard.leaves_unsaved("README.md");
    yard.takes_the_keyboard();
    yard.presses("end");
    yard.renames("NOTES.md");
    yard.waits_for_the_file("NOTES.md");
    yard.opens("NOTES.md");
    assert_eq!(yard.text(), "mine text\n");
}

#[gpui_kit::test]
fn an_unsaved_text_goes_with_its_folder(cx: &mut TestAppContext) {
    let mut yard = yard(cx, &SHOP);
    yard.leaves_unsaved("lib/basket/total.dart");
    yard.takes_the_keyboard();
    yard.presses("home");
    yard.renames("src");
    yard.waits_for_the_file("src/basket/total.dart");
    yard.opens("src/basket/total.dart");
    assert_eq!(yard.text(), "mine text\n");
}

#[gpui_kit::test]
fn a_file_does_not_take_the_name_of_an_unsaved_text(cx: &mut TestAppContext) {
    let mut yard = yard(cx, &SHOP);
    for is_open in [true, false] {
        yard.opens("README.md");
        yard.cx.simulate_input("mine ");
        yard.rests();
        fs::remove_file(yard.path("README.md")).ok();
        if !is_open {
            yard.presses("cmd-w");
        }
        yard.goes_to("pubspec.yaml");
        yard.renames("README.md");
        let problem = "An unsaved text has this name".to_owned();
        let wanted = Some(("README.md".to_owned(), Some(problem)));
        let seen = (yard.rows(), yard.told(), yard.tabs(), yard.here());
        assert_eq!(yard.named(), wanted, "open: {is_open}, {seen:?}");
        assert!(yard.path("pubspec.yaml").is_file());
        yard.presses("escape");
        fs::write(yard.path("README.md"), "text\n").unwrap();
    }
}

#[gpui_kit::test]
fn a_carried_file_is_told_and_can_be_taken_back(cx: &mut TestAppContext) {
    let yard = yard(cx, &SHOP);
    let (from, to) = (yard.path("README.md"), yard.path("lib"));
    yard.files
        .update(yard.cx, |files, cx| files.moves_into(&from, &to, cx));
    frame(yard.cx);
    assert!(yard.path("lib/README.md").is_file());
    assert_eq!(yard.told().as_deref(), Some("README.md is in lib now"));
    yard.cx
        .update(|window, cx| window.click(ids::FILES_UNDO, cx));
    frame(yard.cx);
    assert!(yard.path("README.md").is_file());
}

#[gpui_kit::test]
fn a_name_goes_away_with_the_file_it_was_for(cx: &mut TestAppContext) {
    let mut yard = yard(cx, &SHOP);
    yard.presses("end f2");
    assert!(yard.named().is_some());
    fs::remove_file(yard.path("README.md")).unwrap();
    let files = yard.files.clone();
    wait_until(yard.cx, "the name to go away", |cx| {
        files.read_with(cx, |files, cx| files.name_in_question(cx).is_none())
    });
    assert_eq!(yard.rows(), ["> lib", "> test", "pubspec.yaml"]);
}

#[gpui_kit::test]
fn a_folder_in_which_the_agent_writes_is_not_binned_without_a_question(cx: &mut TestAppContext) {
    let mut yard = yard(cx, &SHOP);
    yard.edits("lib/basket/total.dart", 1);
    yard.takes_the_keyboard();
    yard.presses("home cmd-backspace");
    wait_until(yard.cx, "the question", |cx| {
        cx.update(|window, cx| window.has_active_dialog(cx))
    });
    assert!(yard.path("lib/basket/total.dart").exists());
}
