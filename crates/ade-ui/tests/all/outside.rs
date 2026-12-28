use std::fs;
use std::os::unix::fs::PermissionsExt as _;
use std::path::PathBuf;

use ade_ui::editor::desk::How;
use ade_ui::{outside, toasts};
use gpui_kit::TestAppContext;

use crate::files_tree::{Yard, yard};
use crate::support::{wait_and_tell, wait_until};

const NAME: &str = "lib/\u{43c}\u{43e}\u{439} total.dart";
const TEXT: &str = "one\ntwo\n";

impl Yard<'_> {
    fn has_a_program(&mut self, script: &str) -> PathBuf {
        let app = self
            .room
            .path()
            .canonicalize()
            .unwrap()
            .join("Some Code.app");
        let tool = app.join("Contents/Resources/app/bin/code");
        fs::create_dir_all(tool.parent().unwrap()).unwrap();
        fs::write(&tool, script).unwrap();
        fs::set_permissions(&tool, fs::Permissions::from_mode(0o755)).unwrap();
        let known = outside::of("com.microsoft.VSCode", app.clone()).unwrap();
        self.cx.update(|_, cx| outside::knows(vec![known], cx));
        app.join("told")
    }

    fn opens_outside(&mut self) {
        let path = self.path(NAME);
        fs::write(&path, TEXT).unwrap();
        self.cx.update(|window, cx| {
            self.page
                .update(cx, |page, cx| page.open(&path, How::ToStay, window, cx));
        });
        wait_until(self.cx, "the file to be read", |cx| {
            self.page.read_with(cx, |page, cx| {
                let field = page.front().and_then(|front| front.read(cx).field());
                field.is_some_and(|field| *field.read(cx).text() == TEXT)
            })
        });
        self.presses("cmd-up down right");
        self.cx.update(|window, cx| {
            self.page
                .update(cx, |page, cx| page.opens_the_front_outside(window, cx));
        });
    }
}

#[gpui_kit::test]
fn a_file_opens_in_another_program_at_its_line(cx: &mut TestAppContext) {
    let mut yard = yard(cx, &[NAME]);
    let told = yard.has_a_program("#!/bin/sh\nprintf '%s\\n' \"$@\" > \"${0%/Contents/*}/told\"\n");
    yard.opens_outside();
    let path = yard.path(NAME);
    let wanted = format!("-g\n{}:2:2\n", path.display());
    wait_and_tell(yard.cx, "the program to be told", |_| {
        let told = fs::read_to_string(&told);
        let is_told = told.as_ref().is_ok_and(|told| *told == wanted);
        (!is_told).then(|| format!("it was told {told:?}"))
    });
}

#[gpui_kit::test]
fn a_program_that_does_not_open_is_named(cx: &mut TestAppContext) {
    let mut yard = yard(cx, &[NAME]);
    yard.has_a_program("#!/bin/sh\nexit 3\n");
    yard.opens_outside();
    wait_until(yard.cx, "the word about it", |cx| {
        let shown = cx.update(|_, cx| toasts::shown(cx));
        shown
            .iter()
            .any(|toast| toast.message().contains("VS Code"))
    });
}
