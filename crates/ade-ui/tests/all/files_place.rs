use std::fs;
use std::path::PathBuf;
use std::sync::Arc;

use ade_core::BusEvent;
use ade_ui::cockpit::CenterView;
use ade_ui::ids;
use gpui_kit::TestAppContext;
use gpui_kit::test::TestWindowExt as _;

use crate::files_tree::{Yard, yard};
use crate::support::board::says;
use crate::support::{feed, frame, wait_until};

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

impl Yard<'_> {
    fn shows_now(&mut self, id: &'static str) -> bool {
        frame(self.cx);
        self.cx.update(|window, _| window.try_find(id).is_some())
    }

    fn misses_the_folder(&mut self) {
        let files = self.files.clone();
        wait_until(self.cx, "the folder to be missed", |cx| {
            frame(cx);
            files.read_with(cx, |files, _| files.is_gone())
        });
    }
}

#[gpui_kit::test]
fn a_project_folder_that_is_gone_is_told_as_in_commits(cx: &mut TestAppContext) {
    let mut yard = yard(cx, &[]);
    yard.misses_the_folder();
    assert!(yard.shows_now(ids::FILES_GONE));
    assert!(!yard.shows_now(ids::FILES_ADD), "nothing is made in it");
}

#[gpui_kit::test]
fn a_copy_that_is_gone_is_not_a_project_that_is_gone(cx: &mut TestAppContext) {
    let mut yard = yard(cx, &["menu.js"]);
    assert!(yard.shows_now(ids::FILES_ADD) && !yard.shows_now(ids::FILES_GONE));
    let copy = yard.path("").parent().unwrap().join("slot-3");
    let mut session = yard.session.clone();
    session.project_root = copy.clone();
    session.slot = Some(3);
    session.updated_at += chrono::Duration::milliseconds(5);
    let moved = BusEvent::Session(Arc::new(session));
    feed(&yard.shell, yard.cx, vec![moved]);
    assert_eq!(yard.shown_folder(), copy);
    yard.misses_the_folder();
    assert!(!yard.shows_now(ids::FILES_GONE) && !yard.shows_now(ids::FILES_ADD));
}
