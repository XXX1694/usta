use ade_ui::cockpit::GitAction;
use ade_ui::ids;
use gpui_kit::test::TestWindowExt as _;
use gpui_kit::{ElementId, TestAppContext, px, size};

use crate::editor_merge::{Bench, two_branches};
use crate::support::review::FILE;
use crate::support::settings::click;
use crate::support::{frame, open, wait_until};

const HERE: &str = ids::MERGE_PLACE;

fn label(bench: &mut Bench<'_>, id: ElementId) -> Option<String> {
    frame(bench.cx);
    bench.cx.update(|window, _| {
        let found = window.try_find(id)?;
        found.label().map(ToString::to_string)
    })
}

fn drops(bench: &mut Bench<'_>, place: &str) -> [Option<String>; 2] {
    ["mine", "theirs"].map(|side| label(bench, ids::merge_drops(place, side)))
}

fn said(mine: &str, theirs: &str) -> [Option<String>; 2] {
    [mine, theirs].map(|told| Some(told.to_owned()))
}

fn merges(bench: &mut Bench<'_>, other: &str) {
    bench.acts(GitAction::MergeHere(other.to_owned()));
    bench
        .desk
        .wait_for(bench.cx, "the merge", |view| view.merging.is_some());
    let file = bench.desk.repo.root.join(FILE);
    bench.desk.cockpit.update(bench.cx, |cockpit, cx| {
        cockpit.open_at(file, None, cx);
    });
    bench.stands_at(0, 0);
}

#[gpui_kit::test]
fn before_a_side_is_taken_it_is_said_what_goes(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let mut bench = two_branches(&shell, cx);
    merges(&mut bench, "theirs");
    let first = said("“Mine” drops 1 line: THREE", "“Theirs” drops 1 line: three");
    assert_eq!(drops(&mut bench, HERE), first);
    for side in [ids::MERGE_ALL_MINE, ids::MERGE_ALL_THEIRS] {
        let all = label(&mut bench, ids::merge_drops(side, "all"));
        assert_eq!(all.as_deref(), Some("drops 2 lines"), "{side}");
    }

    click(ids::MERGE_THEIRS, bench.cx);
    bench.stands_at(1, 1);
    let second = said(
        "“Mine” drops 1 line: 150, theirs",
        "“Theirs” drops 1 line: 150, mine",
    );
    assert_eq!(drops(&mut bench, HERE), second);
    let all = label(&mut bench, ids::merge_drops(ids::MERGE_ALL_MINE, "all"));
    assert_eq!(all, None, "one place is left, and it is told above");
}

#[gpui_kit::test]
fn in_a_narrow_window_it_is_said_at_the_place_and_for_all_of_them(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let mut bench = two_branches(&shell, cx);
    let server = "refs/remotes/origin/main";
    bench.desk.repo.git(&["update-ref", server, "theirs"]);
    merges(&mut bench, "origin/main");
    let first = said(
        "“On this Mac” drops 1 line: THREE",
        "“On the server” drops 1 line: three",
    );
    assert_eq!(drops(&mut bench, HERE), first);

    bench.cx.simulate_resize(size(px(620.), px(640.)));
    let path = bench.desk.repo.root.join(FILE);
    let place = format!("{}#0", path.display());
    let parts = ["drops-mine", "drops-theirs"].map(|part| ids::code_site(&place, part));
    wait_until(bench.cx, "the narrow view", |cx| {
        frame(cx);
        cx.update(|window, _| {
            let mut parts = parts.iter();
            parts.all(|part| window.try_find(part.clone()).is_some())
        })
    });
    assert_eq!(parts.map(|part| label(&mut bench, part)), first);
    let [mine, theirs] = drops(&mut bench, ids::CODE_REASON).map(Option::unwrap);
    assert!(
        mine.ends_with("drops 2 lines: THREE · 150, theirs"),
        "{mine}"
    );
    assert!(
        theirs.ends_with("drops 2 lines: three · 150, mine"),
        "{theirs}"
    );
}

#[gpui_kit::test]
fn long_lines_are_told_from_where_they_differ_at_the_place_too(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let mut bench = two_branches(&shell, cx);
    let long = |by: u8| format!("return `${{(price.cents / 100).toFixed({by})}} EUR`;\n");
    for (branch, by) in [("theirs", 0), ("main", 2)] {
        let repo = &bench.desk.repo;
        repo.git(&["checkout", "--quiet", branch]);
        let text = repo.read(FILE);
        let third = ["three\n", "THREE\n"].into_iter();
        let text = third.fold(text, |text, line| text.replace(line, &long(by)));
        repo.write(FILE, &text);
        repo.commit_all("long");
    }
    merges(&mut bench, "theirs");
    let wanted = said(
        "“Mine” drops 1 line: …100).toFixed(0)} EUR`;",
        "“Theirs” drops 1 line: …100).toFixed(2)} EUR`;",
    );
    assert_eq!(drops(&mut bench, HERE), wanted);
    bench.cx.simulate_resize(size(px(620.), px(640.)));
    let path = bench.desk.repo.root.join(FILE);
    let place = format!("{}#0", path.display());
    let parts = ["drops-mine", "drops-theirs"].map(|part| ids::code_site(&place, part));
    wait_until(bench.cx, "the narrow view", |cx| {
        frame(cx);
        cx.update(|window, _| window.try_find(parts[0].clone()).is_some())
    });
    assert_eq!(parts.map(|part| label(&mut bench, part)), wanted);
}
