use std::fs;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use ade_core::{AgentStatus, BusEvent};
use ade_files::Choice;
use ade_git::Side;
use ade_ui::cockpit::GitAction;
use ade_ui::editor::document::Document;
use ade_ui::editor::reasons::Reason;
use ade_ui::editor::settle::Pick;
use ade_ui::ids;
use gpui_kit::component::WindowExt as _;
use gpui_kit::test::TestWindowExt as _;
use gpui_kit::{Entity, TestAppContext};

use crate::editor_merge::{Bench, LEFT, joined, two_branches};
use crate::support::agent::status;
use crate::support::repo::lines;
use crate::support::review::FILE;
use crate::support::settings::click;
use crate::support::{feed, frame, open, open_session, project, session, wait_until};

const A_WHILE: Duration = Duration::from_secs(3);
const MARK: &str = "<<<<<<< ";

fn mine() -> String {
    let text = lines(200).replace("line 3\n", "three\n");
    text.replace("line 150\n", "150, mine\n")
}

impl Bench<'_> {
    fn file(&self) -> PathBuf {
        self.desk.repo.root.join(FILE)
    }

    fn on_the_disk(&self) -> String {
        self.desk.repo.read(FILE)
    }

    fn opens(&mut self) {
        let file = self.file();
        self.desk.cockpit.update(self.cx, |cockpit, cx| {
            cockpit.open_at(file.clone(), None, cx);
        });
        let page = self.page.clone();
        wait_until(self.cx, "the file to be read", |cx| {
            page.read_with(cx, |page, cx| {
                let front = page.front().map(|front| front.read(cx));
                front.is_some_and(|front| front.path() == file && front.field().is_some())
            })
        });
        frame(self.cx);
    }

    fn looks(&mut self) {
        self.document().update_in(self.cx, |document, window, cx| {
            document.looks(window, cx);
        });
        for _ in 0..4 {
            frame(self.cx);
        }
        self.cx.executor().advance_clock(A_WHILE);
        frame(self.cx);
    }

    fn picks_everything(&mut self, choice: Choice) {
        self.document().update_in(self.cx, |document, window, cx| {
            document.picks(Pick::All(choice), window, cx);
        });
        frame(self.cx);
        frame(self.cx);
    }

    fn merges(&mut self) {
        self.acts(GitAction::MergeHere("theirs".to_owned()));
        self.desk
            .wait_for(self.cx, "the merge", |view| view.merging.is_some());
    }

    fn merges_under_the_tab(&mut self) {
        let tab = self.document();
        self.merges();
        let first = self.document().read_with(self.cx, |document, _| {
            document
                .path()
                .strip_prefix(&self.desk.repo.root)
                .unwrap()
                .to_owned()
        });
        assert_eq!(first, PathBuf::from(LEFT), "the first file is shown");
        self.opens();
        assert_eq!(self.document(), tab, "the tab is the one that was open");
    }

    fn document(&mut self) -> Entity<Document> {
        let front = self
            .page
            .read_with(self.cx, |page, _| page.front().cloned());
        front.unwrap()
    }

    fn nobody_has_chosen(&mut self) {
        let written = self.on_the_disk();
        assert_eq!(written.matches(MARK).count(), 2, "nothing was written");
        assert!(self.left().contains(&FILE.to_owned()), "git waits for it");
    }

    fn reasons(&mut self) -> Vec<Reason> {
        self.page.read_with(self.cx, |page, cx| {
            page.front()
                .map_or_else(Vec::new, |front| front.read(cx).reasons())
        })
    }
}

#[gpui_kit::test]
fn a_tab_opened_before_the_conflict_takes_no_side_by_itself(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let mut bench = two_branches(&shell, cx);
    bench.opens();
    assert_eq!(bench.text(), mine());
    bench.merges_under_the_tab();
    bench.looks();
    bench.nobody_has_chosen();
    bench.stands_at(0, 0);
    assert_eq!(bench.text(), joined("three\n", "150, mine\n"));
    click(ids::MERGE_ALL_MINE, bench.cx);
    let (file, whole) = (bench.file(), joined("three\n", "150, mine\n"));
    wait_until(bench.cx, "what the person chose", |_| {
        fs::read_to_string(&file).unwrap() == whole
    });
}

#[gpui_kit::test]
fn what_was_not_saved_before_the_conflict_stands_in_it(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let mut bench = two_branches(&shell, cx);
    bench.opens();
    bench.cx.update(|window, cx| window.press("cmd-up", cx));
    bench.cx.simulate_input("typed ");
    bench.merges_under_the_tab();
    bench.looks();
    bench.nobody_has_chosen();
    bench.stands_at(0, 0);
    let with_mine = format!("typed {}", joined("three\n", "150, mine\n"));
    assert_eq!(bench.text(), with_mine);
}

#[gpui_kit::test]
fn a_line_typed_where_git_joined_by_itself_is_asked_about_first(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let mut bench = two_branches(&shell, cx);
    bench.opens();
    let field = bench.document();
    let field = field.read_with(bench.cx, |front, _| front.field().cloned());
    field.unwrap().update(bench.cx, |field, cx| {
        let at = field.text().to_string().find("line 80\n").unwrap();
        field.set_selected_range(at..at, cx);
    });
    bench.cx.simulate_input("typed ");
    bench.merges_under_the_tab();
    bench.looks();
    bench.nobody_has_chosen();
    assert!(bench.text().contains("\ntyped line 80\n"));
    let asked = bench.reasons();
    let is_asked = |reason: &Reason| matches!(reason, Reason::Clash { .. });
    assert!(asked.iter().any(is_asked), "{asked:?}");
    bench.picks_everything(Choice::Ours);
    bench.looks();
    bench.nobody_has_chosen();
    bench.stands_at(0, 0);
    let typed = joined("three\n", "150, mine\n").replace("80, only theirs", "typed line 80");
    assert_eq!(bench.text(), typed);
}

#[gpui_kit::test]
fn a_rebase_that_stopped_writes_nothing_into_an_open_tab_by_itself(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let mut bench = two_branches(&shell, cx);
    bench.opens();
    assert!(!bench.desk.repo.try_git(&["rebase", "theirs"]));
    bench.looks();
    bench.nobody_has_chosen();
    bench.stands_at(0, 0);
    assert_eq!(bench.text(), joined("THREE\n", "150, theirs\n"));
}

#[gpui_kit::test]
fn what_the_agent_settles_is_not_taken_from_under_his_hands(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let mut bench = two_branches(&shell, cx);
    bench.opens();
    bench.merges_under_the_tab();
    bench.looks();
    let his = joined("three, THREE\n", "150, ours\n");
    fs::write(bench.file(), &his).unwrap();
    bench.looks();
    assert_eq!(bench.text(), his);
    assert_eq!(bench.on_the_disk(), his);
    assert!(
        bench.left().contains(&FILE.to_owned()),
        "git was not told by anybody"
    );
    bench.desk.cockpit.update(bench.cx, |cockpit, cx| {
        cockpit.refresh_git(&bench.desk.repo.root, cx);
    });
    let settles = ids::code_act(0);
    wait_until(bench.cx, "the button that tells git", |cx| {
        cx.update(|window, _| window.try_find(settles.clone()).is_some())
    });
    click(settles, bench.cx);
    wait_until(bench.cx, "git to hear of it", |_| {
        bench
            .desk
            .repo
            .git(&["diff", "--name-only", "--diff-filter=U"])
            == LEFT
    });
    assert_eq!(bench.on_the_disk(), his);
}

#[gpui_kit::test]
fn a_file_with_marks_left_in_it_is_not_settled(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let mut bench = two_branches(&shell, cx);
    bench.merges();
    let broken = bench.on_the_disk().replacen("=======\n", "", 1);
    fs::write(bench.file(), &broken).unwrap();
    bench.opens();
    bench.cx.update(|window, cx| window.press("cmd-up", cx));
    bench.cx.simulate_input("typed ");
    bench.cx.update(|window, cx| window.press("cmd-s", cx));
    let (file, saved) = (bench.file(), format!("typed {broken}"));
    wait_until(bench.cx, "the file to be saved", |_| {
        fs::read_to_string(&file).unwrap() == saved
    });
    bench.looks();
    assert!(bench.left().contains(&FILE.to_owned()));
}

#[gpui_kit::test]
fn a_file_is_settled_whichever_session_is_in_front(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let mut bench = two_branches(&shell, cx);
    bench.merges();
    bench.opens();
    bench.stands_at(0, 0);
    let trips = project("trips");
    let other = session(&trips, "Plan the trip", AgentStatus::Idle);
    feed(
        &shell,
        bench.cx,
        vec![
            BusEvent::Project(Arc::new(trips)),
            BusEvent::Session(Arc::new(other.clone())),
        ],
    );
    open_session(&shell, bench.cx, other.id);
    bench.picks_everything(Choice::Theirs);
    let repo = &bench.desk.repo;
    wait_until(bench.cx, "git to hear of it", |_| {
        repo.git(&["diff", "--name-only", "--diff-filter=U"]) == LEFT
    });
}

#[gpui_kit::test]
fn a_merge_is_not_given_up_while_an_agent_works_in_it(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let mut bench = two_branches(&shell, cx);
    bench.merges();
    bench.opens();
    bench.stands_at(0, 0);
    status(&shell, bench.desk.session, AgentStatus::Working, bench.cx);
    frame(bench.cx);
    let rests = bench
        .cx
        .update(|window, _| window.find(ids::MERGE_GIVE_UP).disabled());
    assert_eq!(rests, Some(true));
    click(ids::MERGE_GIVE_UP, bench.cx);
    let asks = bench.cx.update(|window, cx| window.has_active_dialog(cx));
    assert!(!asks, "his files stay under his hands");
}

#[gpui_kit::test]
fn a_giving_up_that_failed_forgets_nothing_later(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let mut bench = two_branches(&shell, cx);
    bench.merges();
    bench.opens();
    bench.stands_at(0, 0);
    let lock = bench.desk.repo.root.join(".git/index.lock");
    fs::write(&lock, "").unwrap();
    click(ids::MERGE_GIVE_UP, bench.cx);
    frame(bench.cx);
    click(ids::QUESTION_ANSWER, bench.cx);
    bench.desk.wait_for_git(bench.cx);
    fs::remove_file(&lock).unwrap();
    bench.picks_everything(Choice::Theirs);
    let (file, whole) = (bench.file(), joined("THREE\n", "150, theirs\n"));
    wait_until(bench.cx, "the file to be written", |_| {
        fs::read_to_string(&file).unwrap() == whole
    });
    bench.acts(GitAction::TakeASide {
        path: LEFT.to_owned(),
        side: Side::Ours,
    });
    bench.waits_for_a_whole_merge();
    bench.opens();
    bench.cx.update(|window, cx| window.press("cmd-up", cx));
    bench.cx.simulate_input("later ");
    bench.acts(GitAction::FinishTheMerge);
    bench
        .desk
        .wait_for(bench.cx, "the merge to be over", |view| {
            view.merging.is_none()
        });
    bench.looks();
    assert_eq!(bench.text(), format!("later {whole}"));
}

#[gpui_kit::test]
fn a_place_the_agent_settled_among_the_marks_is_not_asked_about(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let mut bench = two_branches(&shell, cx);
    bench.opens();
    bench.merges_under_the_tab();
    bench.looks();
    let parted = bench.on_the_disk();
    let (from, to) = (
        parted.find(MARK).unwrap(),
        parted.find(">>>>>>> theirs\n").unwrap() + ">>>>>>> theirs\n".len(),
    );
    let half = format!("{}three, THREE\n{}", &parted[..from], &parted[to..]);
    fs::write(bench.file(), &half).unwrap();
    bench.looks();
    assert_eq!(bench.text(), joined("three, THREE\n", "150, mine\n"));
    assert_eq!(bench.on_the_disk(), half, "nothing was written");
    let left = bench.stage().map(|stage| (stage.places, stage.settled));
    assert_eq!(left, Some((1, 0)));
}

#[gpui_kit::test]
fn what_was_chosen_stays_chosen_when_another_line_changes(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let mut bench = two_branches(&shell, cx);
    bench.opens();
    bench.merges_under_the_tab();
    bench.looks();
    bench.stands_at(0, 0);
    click(ids::MERGE_MINE, bench.cx);
    bench.stands_at(1, 1);
    let parted = bench.on_the_disk();
    let changed = parted.replace("line 100\n", "100, the agent\n");
    fs::write(bench.file(), &changed).unwrap();
    bench.looks();
    bench.stands_at(1, 1);
    assert_eq!(bench.on_the_disk(), changed, "nothing was written");
    click(ids::MERGE_MINE, bench.cx);
    let whole = joined("three\n", "150, mine\n").replace("line 100\n", "100, the agent\n");
    let file = bench.file();
    wait_until(bench.cx, "both choices and the line of the agent", |_| {
        fs::read_to_string(&file).unwrap() == whole
    });
}
