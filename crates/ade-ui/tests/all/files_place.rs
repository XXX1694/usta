use std::fs;
use std::path::PathBuf;
use std::sync::Arc;

use ade_core::BusEvent;
use ade_ui::cockpit::CenterView;
use gpui_kit::TestAppContext;

use crate::files_tree::{Yard, yard};
use crate::support::board::says;
use crate::support::{feed, frame};

const COPY: &str = "worktree 3";

impl Yard<'_> {
    fn shown_folder(&mut self) -> PathBuf {
        frame(self.cx);
        frame(self.cx);
        self.files
            .read_with(self.cx, |files, _| files.root().to_owned())
    }

    fn opens_the_file(&mut self, path: PathBuf) {
        let cockpit = self
            .shell
            .read_with(self.cx, |shell, _| shell.cockpit().clone());
        cockpit.update(self.cx, |cockpit, cx| cockpit.open_in_code(path, false, cx));
        frame(self.cx);
    }
}

#[gpui_kit::test]
fn home_shows_the_folder_of_the_project_and_a_session_its_copy(cx: &mut TestAppContext) {
    let mut yard = yard(cx, &["menu.js"]);
    let project = yard.path("");
    let copy = project.parent().unwrap().join("slot-3");
    fs::create_dir_all(&copy).unwrap();
    fs::write(copy.join("menu.js"), "cocoa\n").unwrap();
    let mut session = yard.session.clone();
    session.project_root = copy.clone();
    session.slot = Some(3);
    session.updated_at += chrono::Duration::milliseconds(5);
    let moved = BusEvent::Session(Arc::new(session));
    feed(&yard.shell, yard.cx, vec![moved]);
    assert_eq!(yard.shown_folder(), copy, "the session is open");

    let cockpit = yard
        .shell
        .read_with(yard.cx, |shell, _| shell.cockpit().clone());
    cockpit.update(yard.cx, |cockpit, cx| cockpit.show_home(cx));
    assert_eq!(yard.shown_folder(), project.join(""));

    yard.opens_the_file(project.join("menu.js"));
    assert_eq!(yard.shown_folder(), project.join(""), "its file is open");
    assert_eq!(yard.view(), CenterView::Code);
    assert!(!says(yard.cx, COPY));

    yard.opens_the_file(copy.join("menu.js"));
    assert_eq!(yard.shown_folder(), copy);
    assert!(says(yard.cx, COPY), "a file of a copy says whose it is");
}
