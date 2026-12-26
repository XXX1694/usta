use std::fs;
use std::os::unix::fs::symlink;
use std::path::{Path, PathBuf};
use std::time::Duration;

use ade_git::Side;
use ade_ui::cockpit::{GitAction, PanelTab};
use ade_ui::editor::page::CodePage;
use ade_ui::editor::reasons::Reason;
use ade_ui::{Shell, ids, shortcuts};
use gpui_kit::test::TestWindowExt as _;
use gpui_kit::{Entity, TestAppContext, VisualTestContext};

use crate::editor_merge::{Bench, LEFT, two_branches};
use crate::support::forge::stands_on_a_sent_branch;
use crate::support::repo::lines;
use crate::support::review::{Desk, FILE, desk};
use crate::support::settings::{click, typed};
use crate::support::wakeups::live_for;
use crate::support::{frame, open, wait_until};

const ANSWERED: Duration = Duration::from_secs(2);
const UNFOLDED: Duration = Duration::from_millis(600);

struct Work<'a> {
    desk: Desk,
    page: Entity<CodePage>,
    cx: &'a mut VisualTestContext,
}

fn work<'a>(shell: &Entity<Shell>, cx: &'a mut VisualTestContext) -> Work<'a> {
    let desk = desk(shell, cx);
    let page = shell.read_with(cx, |shell, _| shell.code().clone());
    let home = desk.repo.base.join("data");
    cx.update(|window, cx| {
        shortcuts::bind_keys(cx);
        shortcuts::bind(shell, window, cx);
        page.update(cx, |page, cx| page.keeps_at(&home, window, cx));
    });
    Work { desk, page, cx }
}

fn label(cx: &mut VisualTestContext, id: &'static str) -> Option<String> {
    frame(cx);
    cx.update(|window, _| {
        let found = window.try_find(id)?;
        found.label().map(ToString::to_string)
    })
}

fn writes(page: &Entity<CodePage>, desk: &Desk, file: &Path, cx: &mut VisualTestContext) {
    desk.cockpit.update(cx, |cockpit, cx| {
        cockpit.open_at(file.to_owned(), None, cx);
    });
    wait_until(cx, "the file to be read", |cx| {
        page.read_with(cx, |page, cx| {
            let front = page.front().map(|front| front.read(cx));
            front.is_some_and(|front| front.path() == file && front.field().is_some())
        })
    });
    frame(cx);
    cx.update(|window, cx| window.press("cmd-up", cx));
    cx.simulate_input("mine ");
    frame(cx);
    desk.cockpit.update(cx, |cockpit, cx| {
        cockpit.show_panel(PanelTab::Changes, cx);
    });
    live_for(UNFOLDED, cx);
}

impl Work<'_> {
    fn file(&self) -> PathBuf {
        self.desk.repo.root.join(FILE)
    }

    fn writes_by_hand(&mut self) {
        writes(&self.page, &self.desk, &self.file(), self.cx);
    }

    fn commits(&mut self) {
        typed(ids::CHANGES_MESSAGE, "Reword the notes", self.cx);
        click(ids::CHANGES_COMMIT, self.cx);
    }

    fn committed(&self) -> String {
        self.desk.repo.git(&["show", &format!("HEAD:{FILE}")])
    }
}

#[gpui_kit::test]
fn a_commit_saves_what_is_on_the_screen_and_takes_it(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let mut work = work(&shell, cx);
    work.desk.edit(work.cx);
    let elsewhere = work.desk.repo.base.join("elsewhere.txt");
    fs::write(&elsewhere, "text\n").unwrap();
    writes(&work.page, &work.desk, &elsewhere, work.cx);
    let word = label(work.cx, ids::CHANGES_COMMIT);
    assert_eq!(word.as_deref(), Some("Commit"), "it is not of this folder");

    work.writes_by_hand();
    let word = label(work.cx, ids::CHANGES_COMMIT);
    assert_eq!(word.as_deref(), Some("Save and commit"));
    work.commits();
    work.desk
        .wait_for(work.cx, "the commit", |view| view.files.is_empty());
    assert!(work.committed().starts_with("mine line 1\nline two\n"));
    assert!(work.desk.repo.read(FILE).starts_with("mine line 1\n"));
    let other = fs::read_to_string(&elsewhere).unwrap();
    assert_eq!(other, "text\n", "nobody asked to save it");
}

#[gpui_kit::test]
fn a_commit_takes_what_was_written_through_a_link(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let mut work = work(&shell, cx);
    let link = work.desk.repo.root.join("src/short.txt");
    symlink("notes.txt", &link).unwrap();
    work.desk.repo.commit_all("a second name");
    work.desk.edit(work.cx);
    writes(&work.page, &work.desk, &link, work.cx);
    let word = label(work.cx, ids::CHANGES_COMMIT);
    assert_eq!(word.as_deref(), Some("Save and commit"));
    work.commits();
    work.desk
        .wait_for(work.cx, "the commit", |view| view.files.is_empty());
    assert!(work.committed().starts_with("mine line 1\nline two\n"));
    assert!(link.is_symlink());
}

#[gpui_kit::test]
fn a_file_that_was_staged_goes_as_it_is_on_the_screen(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let mut work = work(&shell, cx);
    work.desk.edit(work.cx);
    let session = work.desk.session;
    work.desk.cockpit.update(work.cx, |cockpit, cx| {
        cockpit.git_act(session, GitAction::Stage(FILE.to_owned()), cx);
    });
    work.desk
        .wait_for(work.cx, "the file to be staged", |view| {
            view.snapshot.files.iter().any(|file| file.staged.is_some())
        });
    work.writes_by_hand();
    work.commits();
    work.desk
        .wait_for(work.cx, "the commit", |view| view.files.is_empty());
    assert!(work.committed().starts_with("mine line 1\nline two\n"));
}

#[gpui_kit::test]
fn what_cannot_be_saved_is_not_committed_and_says_why(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let mut work = work(&shell, cx);
    work.desk.edit(work.cx);
    work.writes_by_hand();
    let theirs = lines(30).replace("line 1\n", "line one\n");
    work.desk.repo.write(FILE, &theirs);
    work.commits();
    let page = work.page.clone();
    wait_until(work.cx, "the reason", |cx| {
        page.read_with(cx, |page, cx| {
            let reasons = page.front().map(|front| front.read(cx).reasons());
            let is_asked = |reason: &Reason| matches!(reason, Reason::ChooseFirst(_));
            reasons.is_some_and(|reasons| reasons.iter().any(is_asked))
        })
    });
    live_for(ANSWERED, work.cx);
    let last = work.desk.repo.git(&["log", "-1", "--format=%s"]);
    assert_eq!(last.trim(), "notes", "nothing is committed");
    assert_eq!(work.desk.repo.read(FILE), theirs, "nor written over");
    let front = work
        .page
        .read_with(work.cx, |page, _| page.path_in_front().map(Path::to_owned));
    assert_eq!(front, Some(work.file()));
}

#[gpui_kit::test]
fn before_a_push_it_is_said_what_is_not_saved(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let mut work = work(&shell, cx);
    stands_on_a_sent_branch(&work.desk);
    work.desk.wait_for(work.cx, "the branch", |view| {
        view.snapshot.upstream.is_some() && view.repo.is_some()
    });
    work.desk.edit(work.cx);
    work.commits();
    work.desk
        .wait_for(work.cx, "the commit", |view| view.files.is_empty());
    live_for(ANSWERED, work.cx);
    assert_eq!(label(work.cx, ids::CHANGES_UNSAVED), None);

    work.writes_by_hand();
    let told = label(work.cx, ids::CHANGES_UNSAVED);
    assert_eq!(told.as_deref(), Some("notes.txt, not saved"));
    click(ids::CHANGES_SAVE, work.cx);
    work.desk
        .wait_for(work.cx, "the change", |view| !view.files.is_empty());
    assert!(work.desk.repo.read(FILE).starts_with("mine line 1\n"));
    assert_eq!(label(work.cx, ids::CHANGES_UNSAVED), None);
}

fn a_settled_merge<'a>(shell: &Entity<Shell>, cx: &'a mut VisualTestContext) -> Bench<'a> {
    let mut bench = two_branches(shell, cx);
    bench.acts(GitAction::MergeHere("theirs".to_owned()));
    bench
        .desk
        .wait_for(bench.cx, "the merge", |view| view.merging.is_some());
    for path in [FILE, LEFT] {
        bench.acts(GitAction::TakeASide {
            path: path.to_owned(),
            side: Side::Ours,
        });
    }
    bench.waits_for_a_whole_merge();
    let file = bench.desk.repo.root.join(FILE);
    writes(&bench.page, &bench.desk, &file, bench.cx);
    bench
}

fn finishes(bench: &mut Bench<'_>) {
    click(ids::MERGE_FINISH, bench.cx);
    bench
        .desk
        .wait_for(bench.cx, "the merge to be over", |view| {
            view.merging.is_none()
        });
    let made = bench.desk.repo.git(&["show", &format!("HEAD:{FILE}")]);
    assert!(made.starts_with("mine line 1\n"), "{}", &made[..20]);
    assert_eq!(bench.desk.repo.git(&["status", "--porcelain"]), "");
}

#[gpui_kit::test]
fn a_merge_takes_what_is_on_the_screen(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let mut bench = a_settled_merge(&shell, cx);
    let word = label(bench.cx, ids::MERGE_FINISH);
    assert_eq!(word.as_deref(), Some("Save and finish the merge"));
    let word = label(bench.cx, ids::CHANGES_FINISH_MERGE);
    assert_eq!(word.as_deref(), Some("Save and finish the merge"));
    finishes(&mut bench);
}

#[gpui_kit::test]
fn a_merge_takes_what_was_saved_by_key_before_its_end(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let mut bench = a_settled_merge(&shell, cx);
    let page = bench.page.clone();
    bench
        .cx
        .update(|window, cx| page.update(cx, |page, cx| page.save_by_key(window, cx)));
    let (cockpit, repo) = (bench.desk.cockpit.clone(), &bench.desk.repo);
    wait_until(bench.cx, "the text to be saved", |cx| {
        let is_saved = repo.read(FILE).starts_with("mine ");
        is_saved && cockpit.read_with(cx, |cockpit, _| cockpit.unsaved_files().is_empty())
    });
    let word = label(bench.cx, ids::MERGE_FINISH);
    assert_eq!(word.as_deref(), Some("Finish the merge"));
    finishes(&mut bench);
}
