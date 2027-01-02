use std::path::PathBuf;
use std::time::Duration;

use ade_git::Side;
use ade_ui::cockpit::GitAction;
use ade_ui::editor::document::Stage;
use ade_ui::editor::page::CodePage;
use ade_ui::editor::reasons::Reason;
use ade_ui::{Shell, ids, shortcuts};
use gpui_kit::test::TestWindowExt as _;
use gpui_kit::{AppContext as _, Entity, TestAppContext, VisualTestContext};

use crate::support::repo::lines;
use crate::support::review::{Desk, FILE, desk};
use crate::support::settings::click;
use crate::support::{frame, open, wait_until};

pub const LEFT: &str = "src/left.txt";

pub struct Bench<'a> {
    pub desk: Desk,
    pub page: Entity<CodePage>,
    pub home: PathBuf,
    pub cx: &'a mut VisualTestContext,
}

pub fn two_branches<'a>(shell: &Entity<Shell>, cx: &'a mut VisualTestContext) -> Bench<'a> {
    let desk = desk(shell, cx);
    let repo = &desk.repo;
    let notes = lines(200);
    repo.write(FILE, &notes);
    repo.write(LEFT, "left\n");
    repo.commit_all("left");
    repo.git(&["checkout", "--quiet", "-b", "theirs"]);
    let theirs = notes
        .replace("line 3\n", "THREE\n")
        .replace("line 150\n", "150, theirs\n");
    repo.write(FILE, &theirs.replace("line 80\n", "80, only theirs\n"));
    repo.git(&["rm", "--quiet", LEFT]);
    repo.commit_all("theirs");
    repo.git(&["checkout", "--quiet", "main"]);
    let mine = notes
        .replace("line 3\n", "three\n")
        .replace("line 150\n", "150, mine\n");
    repo.write(FILE, &mine);
    repo.write(LEFT, "left, and mine\n");
    repo.commit_all("mine");
    let page = shell.read_with(cx, |shell, _| shell.code().clone());
    let home = repo.base.join("data");
    cx.update(|window, cx| {
        shortcuts::bind_keys(cx);
        shortcuts::bind(shell, window, cx);
        page.update(cx, |page, cx| page.keeps_at(&home, window, cx));
    });
    desk.cockpit
        .update(cx, |cockpit, cx| cockpit.refresh_git(&desk.repo.root, cx));
    desk.wait_for(cx, "a clean folder", |view| view.files.is_empty());
    Bench {
        desk,
        page,
        home,
        cx,
    }
}

impl Bench<'_> {
    pub fn acts(&mut self, action: GitAction) {
        let session = self.desk.session;
        let has_begun = self
            .desk
            .cockpit
            .update(self.cx, |cockpit, cx| cockpit.git_act(session, action, cx));
        assert!(has_begun);
        self.desk.wait_for_git(self.cx);
    }

    pub fn stage(&mut self) -> Option<Stage> {
        self.page
            .read_with(self.cx, |page, cx| page.front()?.read(cx).stage())
    }

    pub fn stands_at(&mut self, at: usize, settled: usize) {
        let page = self.page.clone();
        let wanted = Stage {
            at,
            settled,
            places: 2,
        };
        wait_until(self.cx, "the place", |cx| {
            page.read_with(cx, |page, cx| {
                page.front().and_then(|front| front.read(cx).stage()) == Some(wanted)
            })
        });
        frame(self.cx);
    }

    pub fn text(&mut self) -> String {
        self.page.read_with(self.cx, |page, cx| {
            let field = page.front().unwrap().read(cx).field().unwrap();
            field.read(cx).text().to_string()
        })
    }

    pub fn left(&self) -> Vec<String> {
        let left = self
            .desk
            .repo
            .git(&["diff", "--name-only", "--diff-filter=U"]);
        left.lines().map(str::to_owned).collect()
    }

    fn leads_to_the_conflict_from_another_file(&mut self) {
        let other = self.desk.repo.root.join("README.md");
        self.desk.cockpit.update(self.cx, |cockpit, cx| {
            cockpit.open_at(other, None, cx);
        });
        wait_until(self.cx, "the way to the conflict", |cx| {
            frame(cx);
            cx.update(|window, _| window.try_find(ids::MERGE_NEXT_FILE).is_some())
        });
        let told = self.cx.update(|window, _| {
            let next = window.find(ids::MERGE_NEXT_FILE);
            next.label().map(str::to_owned)
        });
        assert_eq!(told.as_deref(), Some("Go to the conflict"));
    }

    pub fn sees(&mut self, id: &'static str) -> bool {
        self.cx.update(|window, _| window.try_find(id).is_some())
    }

    pub fn waits_for_a_whole_merge(&mut self) {
        self.desk
            .wait_for(self.cx, "every file to be settled", |view| {
                view.merging.as_ref().is_some_and(|it| it.is_whole())
            });
        frame(self.cx);
    }
}

pub fn joined(third: &str, last: &str) -> String {
    lines(200)
        .replace("line 3\n", third)
        .replace("line 80\n", "80, only theirs\n")
        .replace("line 150\n", last)
}

#[gpui_kit::test]
fn a_conflict_is_settled_place_by_place_and_the_merge_is_made(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let mut bench = two_branches(&shell, cx);
    bench.acts(GitAction::MergeHere("theirs".to_owned()));
    assert_eq!(bench.left(), [LEFT, FILE]);
    let session = bench.desk.session;
    let file = bench.desk.repo.root.join(FILE);
    bench
        .desk
        .wait_for(bench.cx, "the merge", |view| view.merging.is_some());
    bench.leads_to_the_conflict_from_another_file();
    bench.desk.cockpit.update(bench.cx, |cockpit, cx| {
        cockpit.open_at(file.clone(), None, cx);
    });
    bench.stands_at(0, 0);
    assert_eq!(bench.text(), joined("three\n", "150, mine\n"));
    assert!(!bench.sees(ids::MERGE_NEXT_FILE), "the conflict is open");
    for id in [ids::MERGE_BAR, ids::MERGE_THREE, ids::MERGE_OURS_SIDE] {
        assert!(bench.sees(id), "{id}");
    }
    let sides = bench.page.read_with(bench.cx, |page, cx| {
        let front = page.front().unwrap().read(cx);
        front
            .sides()
            .unwrap()
            .map(|side| side.read(cx).text().to_string())
    });
    assert_eq!(sides[0], joined("three\n", "150, mine\n"));
    assert_eq!(sides[1], joined("THREE\n", "150, theirs\n"));

    click(ids::CODE_PLACE_AFTER, bench.cx);
    bench.stands_at(1, 0);
    click(ids::CODE_PLACE_BEFORE, bench.cx);
    bench.stands_at(0, 0);
    click(ids::MERGE_THEIRS, bench.cx);
    bench.stands_at(1, 1);
    assert_eq!(bench.text(), joined("THREE\n", "150, mine\n"));
    assert_eq!(bench.left(), [LEFT, FILE], "nothing is written half way");

    bench.cx.update(|window, cx| window.press("alt-3", cx));
    let whole = joined("THREE\n", "150, mine\n150, theirs\n");
    wait_until(bench.cx, "the file to be written", |_| {
        std::fs::read_to_string(&file).unwrap() == whole
    });
    bench.desk.wait_for(bench.cx, "git to hear of it", |view| {
        view.merging.as_ref().is_some_and(|it| it.left.len() == 1)
    });
    assert_eq!(bench.left(), [LEFT]);
    wait_until(bench.cx, "the next file", |cx| {
        bench.page.read_with(cx, |page, _| {
            page.path_in_front()
                .is_some_and(|path| path.ends_with(LEFT))
        })
    });
    bench.acts(GitAction::TakeASide {
        path: LEFT.to_owned(),
        side: Side::Ours,
    });
    bench.waits_for_a_whole_merge();
    let page = bench.page.clone();
    page.update_in(bench.cx, |page, window, cx| {
        page.finishes_the_merge(session, window, cx);
    });
    bench.desk.wait_for_git(bench.cx);
    let parents = bench.desk.repo.git(&["log", "-1", "--format=%P"]);
    assert_eq!(parents.split_whitespace().count(), 2);
    assert_eq!(bench.desk.repo.read(LEFT), "left, and mine\n");
    assert_eq!(bench.desk.repo.git(&["status", "--porcelain"]), "");
    bench
        .desk
        .wait_for(bench.cx, "the merge to be over", |view| {
            view.merging.is_none()
        });
    frame(bench.cx);
    assert!(!bench.sees(ids::MERGE_BAR));
}

#[gpui_kit::test]
fn a_merge_given_up_brings_back_every_file_and_forgets_the_choice(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let mut bench = two_branches(&shell, cx);
    let before = bench.desk.repo.read(FILE);
    bench.acts(GitAction::MergeHere("theirs".to_owned()));
    let file = bench.desk.repo.root.join(FILE);
    bench
        .desk
        .wait_for(bench.cx, "the merge", |view| view.merging.is_some());
    bench.desk.cockpit.update(bench.cx, |cockpit, cx| {
        cockpit.open_at(file.clone(), None, cx);
    });
    bench.stands_at(0, 0);
    click(ids::MERGE_THEIRS, bench.cx);
    bench.stands_at(1, 1);
    click(ids::MERGE_GIVE_UP, bench.cx);
    frame(bench.cx);
    click(ids::QUESTION_ANSWER, bench.cx);
    bench.desk.wait_for_git(bench.cx);
    bench
        .desk
        .wait_for(bench.cx, "the merge to be over", |view| {
            view.merging.is_none()
        });
    let page = bench.page.clone();
    wait_until(bench.cx, "the text as it was", |cx| {
        page.read_with(cx, |page, cx| {
            let front = page.front().unwrap().read(cx);
            let text = front.field().unwrap().read(cx).text();
            *text == *before && !front.is_edited() && !front.is_of_a_merge()
        })
    });
    assert_eq!(bench.desk.repo.read(FILE), before);
    assert_eq!(bench.desk.repo.git(&["status", "--porcelain"]), "");
}

#[gpui_kit::test]
fn what_was_chosen_is_there_after_a_restart(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let mut bench = two_branches(&shell, cx);
    bench.acts(GitAction::MergeHere("theirs".to_owned()));
    let file = bench.desk.repo.root.join(FILE);
    bench
        .desk
        .wait_for(bench.cx, "the merge", |view| view.merging.is_some());
    bench.desk.cockpit.update(bench.cx, |cockpit, cx| {
        cockpit.open_at(file.clone(), None, cx);
    });
    bench.stands_at(0, 0);
    click(ids::MERGE_THEIRS, bench.cx);
    bench.stands_at(1, 1);
    bench.cx.executor().advance_clock(Duration::from_secs(3));
    frame(bench.cx);
    let (cockpit, home) = (bench.desk.cockpit.clone(), bench.home.clone());
    bench.page = bench.cx.update(|window, cx| {
        let page = cx.new(|cx| CodePage::new(cockpit, window, cx));
        page.update(cx, |page, cx| {
            page.keeps_at(&home, window, cx);
            page.open(&file, ade_ui::editor::desk::How::ToStay, window, cx);
        });
        page
    });
    let page = bench.page.clone();
    wait_until(bench.cx, "the place that is left", |cx| {
        page.read_with(cx, |page, cx| {
            let stage = page.front().and_then(|front| front.read(cx).stage());
            stage.is_some_and(|stage| (stage.at, stage.settled) == (1, 1))
        })
    });
    assert_eq!(bench.text(), joined("THREE\n", "150, mine\n"));
}

#[gpui_kit::test]
fn a_merge_that_would_mix_with_work_nobody_committed_does_not_begin(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let mut bench = two_branches(&shell, cx);
    bench.desk.repo.write(FILE, "not committed\n");
    bench.acts(GitAction::MergeHere("theirs".to_owned()));
    assert!(
        bench.desk.note(bench.cx).unwrap().1,
        "it is told as a trouble"
    );
    assert_eq!(bench.desk.repo.read(FILE), "not committed\n");
    assert_eq!(bench.left(), Vec::<String>::new());
    assert_eq!(bench.stage(), None);
}

#[gpui_kit::test]
fn open_file_during_a_merge_ignores_a_folder(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let mut bench = two_branches(&shell, cx);
    bench.cx.executor().allow_parking();
    bench.acts(GitAction::MergeHere("theirs".to_owned()));
    bench
        .desk
        .wait_for(bench.cx, "the merge", |view| view.merging.is_some());
    let root = bench.desk.repo.root.clone();
    let file = root.join(FILE);
    let page = bench.page.clone();

    page.update_in(bench.cx, |page, window, cx| {
        page.asks_for_a_file(window, cx);
    });
    assert!(bench.cx.did_prompt_for_paths());
    let only_root = root.clone();
    bench
        .cx
        .simulate_path_prompt_response(move |_| Some(vec![only_root]));
    for _ in 0..4 {
        frame(bench.cx);
    }
    let has_root = page.read_with(bench.cx, |page, _| {
        page.desk().tabs().iter().any(|tab| tab.path == root)
    });
    assert!(!has_root);

    page.update_in(bench.cx, |page, window, cx| {
        page.asks_for_a_file(window, cx);
    });
    assert!(bench.cx.did_prompt_for_paths());
    let both = vec![root.clone(), file.clone()];
    bench.cx.simulate_path_prompt_response(move |_| Some(both));
    wait_until(bench.cx, "the file tab only", |cx| {
        page.read_with(cx, |page, _| page.path_in_front() == Some(file.as_path()))
    });
    frame(bench.cx);
    let (has_root, has_not_text) = page.read_with(bench.cx, |page, cx| {
        let has_root = page.desk().tabs().iter().any(|tab| tab.path == root);
        let has_not_text = page
            .front()
            .is_some_and(|front| front.read(cx).reasons().contains(&Reason::NotText));
        (has_root, has_not_text)
    });
    assert!(!has_root);
    assert!(!has_not_text);
}
