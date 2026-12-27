use ade_ui::ids;
use ade_ui::syntax::Open;
use gpui_kit::TestAppContext;
use gpui_kit::test::TestWindowExt;

use crate::support::history::told;
use crate::support::repo::Repo;
use crate::support::review::desk;
use crate::support::{frame, open, wait_until};

const INSIDE: Open = Open::Comment("*/");

#[gpui_kit::test]
fn in_changes_a_comment_of_many_lines_is_drawn_as_one_on_every_line(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let desk = desk(&shell, cx);
    let text = "fn total() {}\n/* why it is\nso in changes\n*/\nfn after() {}\n";
    desk.write(cx, "src/total.rs", text, 1);
    frame(cx);
    assert_eq!(ade_ui::drawn_inside("so in changes"), [INSIDE]);
    assert_eq!(ade_ui::drawn_inside("fn after() {}"), [Open::Nothing]);
}

#[gpui_kit::test]
fn on_the_page_of_a_commit_a_comment_of_many_lines_is_drawn_as_one(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let repo = Repo::new();
    repo.write("src/total.rs", "/* why it is\nso in a commit\n*/\n");
    repo.commit_all("feat: say why");
    let tip = ade_git::find_commit(&repo.root, "HEAD").unwrap();
    let told = told(&shell, repo, cx);
    told.cockpit.update(cx, |cockpit, cx| {
        cockpit.read_commit(told.project, tip, cx);
    });
    wait_until(cx, "the files of the commit", |cx| {
        cx.update(|window, _| window.try_find(ids::commit_file("src/total.rs")).is_some())
    });
    frame(cx);
    assert_eq!(ade_ui::drawn_inside("so in a commit"), [INSIDE]);
}

#[gpui_kit::test]
fn a_folder_whose_watch_did_not_start_is_known_as_not_followed(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let repo = Repo::new();
    repo.write(".gitattributes", "* filter=x\n");
    repo.commit_all("a filter");
    repo.git(&["config", "filter.x.clean", "cat"]);
    let told = told(&shell, repo, cx);
    let session = told.session.id;
    wait_until(cx, "the watch to be refused", |cx| {
        told.cockpit
            .read_with(cx, |cockpit, _| cockpit.does_not_follow_git(session))
    });
}
