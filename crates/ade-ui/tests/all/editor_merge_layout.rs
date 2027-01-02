use std::path::{Path, PathBuf};
use std::sync::Arc;

use ade_ui::cockpit::{GitAction, PanelTab};
use ade_ui::editor::document::Stage;
use ade_ui::editor::page::CodePage;
use ade_ui::{Shell, ids, shortcuts};
use ade_words::{self as say, Tongue, here};
use gpui_kit::component::ActiveTheme as _;
use gpui_kit::test::TestWindowExt as _;
use gpui_kit::{
    App, Bounds, Entity, FontFeatures, FontWeight, Pixels, Point, SharedString, TestAppContext,
    VisualTestContext, Window, point, px, size,
};

use crate::editor_merge::{Bench, two_branches};
use crate::support::repo::lines;
use crate::support::review::{FILE, desk};
use crate::support::{frame, open, wait_and_tell, wait_until};

const OVER_THE_TEXT: Pixels = px(8.);

fn note_width(text: &str, tabular: bool, window: &Window, cx: &App) -> Pixels {
    let mut style = window.text_style();
    style.font_family = cx.theme().font_family.clone();
    style.font_weight = FontWeight::NORMAL;
    if tabular {
        style.font_features = FontFeatures(Arc::new(vec![("tnum".to_owned(), 1)]));
    }
    let run = style.to_run(text.len());
    window
        .text_system()
        .shape_line(SharedString::from(text.to_owned()), px(12.), &[run], None)
        .width
}

fn late_conflict<'a>(shell: &Entity<Shell>, cx: &'a mut VisualTestContext) -> Bench<'a> {
    let desk = desk(shell, cx);
    let repo = &desk.repo;
    let notes = lines(200);
    repo.write(FILE, &notes);
    repo.commit_all("base");
    repo.git(&["checkout", "--quiet", "-b", "theirs"]);
    let theirs = (1..=8)
        .map(|n| format!("theirs replacement line {n} with extra words to fill a narrow view\n"))
        .collect::<String>();
    repo.write(FILE, &notes.replace("line 150\n", &theirs));
    repo.commit_all("theirs");
    repo.git(&["checkout", "--quiet", "main"]);
    repo.write(FILE, &notes.replace("line 150\n", "mine line 150\n"));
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

#[gpui_kit::test]
fn the_merge_bar_keeps_the_settled_count_unclipped(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let mut bench = two_branches(&shell, cx);
    bench.acts(GitAction::MergeHere("theirs".to_owned()));
    bench
        .desk
        .wait_for(bench.cx, "the merge", |view| view.merging.is_some());
    let file = bench.desk.repo.root.join(FILE);
    bench.desk.cockpit.update(bench.cx, |cockpit, cx| {
        cockpit.open_at(file, None, cx);
    });
    bench.stands_at(0, 0);
    for (width, height) in [(1440., 900.), (880., 640.)] {
        for tongue in [Tongue::English, Tongue::Russian] {
            let _here = here(tongue);
            bench.cx.simulate_resize(size(px(width), px(height)));
            frame(bench.cx);
            frame(bench.cx);
            bench.cx.update(|window, cx| {
                let bar = window.find(ids::MERGE_BAR).bounds();
                let settled = window.find(ids::MERGE_SETTLED).bounds();
                let text = say::code::files_settled(0, 2);
                let needed = note_width(&text, true, window, cx);
                assert!(
                    settled.left() >= bar.left() && settled.right() <= bar.right(),
                    "{tongue:?} {width}x{height}: {settled:?} not in {bar:?}"
                );
                assert!(
                    settled.size.width + px(1.) >= needed,
                    "{tongue:?} {width}x{height}: {settled:?} narrower than {needed:?}"
                );
                for id in [ids::MERGE_ASK, ids::MERGE_GIVE_UP, ids::MERGE_FINISH] {
                    if let Some(button) = window.try_find(id) {
                        let bounds = button.bounds();
                        assert!(
                            bounds.left() >= bar.left() && bounds.right() <= bar.right(),
                            "{tongue:?} {width}x{height} {id}: {bounds:?} not in {bar:?}"
                        );
                    }
                }
            });
        }
    }
}

#[gpui_kit::test]
fn the_conflict_edit_hint_fits_at_880(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let mut bench = two_branches(&shell, cx);
    bench.acts(GitAction::MergeHere("theirs".to_owned()));
    bench
        .desk
        .wait_for(bench.cx, "the merge", |view| view.merging.is_some());
    let file = bench.desk.repo.root.join(FILE);
    bench.desk.cockpit.update(bench.cx, |cockpit, cx| {
        cockpit.open_at(file.clone(), None, cx);
    });
    bench.stands_at(0, 0);
    bench.cx.simulate_resize(size(px(880.), px(640.)));
    let key = format!("{}#0", file.display());
    for tongue in [Tongue::English, Tongue::Russian, Tongue::Kazakh] {
        let _here = here(tongue);
        frame(bench.cx);
        frame(bench.cx);
        bench.cx.update(|window, cx| {
            let place = window.find(ids::code_site(&key, "place")).bounds();
            let hint = window.find(ids::code_site(&key, "hint")).bounds();
            let needed = note_width(say::code::or_edit_yours(), false, window, cx);
            assert!(
                hint.left() >= place.left()
                    && hint.right() <= place.right()
                    && hint.bottom() <= place.bottom(),
                "{tongue:?}: hint {hint:?} outside place {place:?}"
            );
            assert!(
                hint.size.width + px(1.) >= needed,
                "{tongue:?}: hint {hint:?} narrower than {needed:?}"
            );
            for part in ["mine", "other", "both"] {
                let button = window.find(ids::code_site(&key, part)).bounds();
                assert!(
                    !hint.intersects(&button),
                    "{tongue:?}: hint {hint:?} overlaps {part} {button:?}"
                );
            }
        });
    }
}

fn outside(name: &str, inner: Option<Bounds<Pixels>>, outer: Bounds<Pixels>) -> Option<String> {
    let Some(inner) = inner else {
        return Some(format!("{name} is not drawn"));
    };
    let is_inside = inner.top() >= outer.top()
        && inner.bottom() <= outer.bottom()
        && inner.left() >= outer.left()
        && inner.right() <= outer.right();
    (!is_inside).then(|| format!("{name} {inner:?} not in {outer:?}"))
}

fn out_of_sight(
    page: &Entity<CodePage>,
    key: &str,
    expects_three: bool,
    window: &mut Window,
    cx: &mut App,
) -> Option<String> {
    let field = page.read(cx).front().unwrap().read(cx).field().unwrap();
    let inside = field.read(cx).input_bounds();
    let corner = point(inside.left(), inside.top() - OVER_THE_TEXT);
    let viewport = Bounds::from_corners(corner, inside.bottom_right());
    let line = field.read(cx).row_bounds(149);
    if let Some(wrong) = outside("line 150", line, viewport) {
        return Some(wrong);
    }
    if !expects_three {
        let mut buttons = ["mine", "other", "both"].into_iter();
        return buttons.find_map(|part| {
            let button = window.try_find(ids::code_site(key, part));
            outside(part, button.map(|button| button.bounds()), viewport)
        });
    }
    if window.try_find(ids::MERGE_THREE).is_none() {
        return Some("the three ways are not drawn".to_owned());
    }
    let seen = Bounds::new(Point::default(), window.viewport_size());
    let mut buttons = [ids::MERGE_MINE, ids::MERGE_THEIRS, ids::MERGE_BOTH].into_iter();
    buttons.find_map(|id| {
        let button = window.try_find(id).map(|button| button.bounds());
        outside(id, button, seen)
    })
}

fn is_drawn(page: &Entity<CodePage>, cx: &mut VisualTestContext) -> bool {
    page.read_with(cx, |page, cx| {
        let field = page.front().and_then(|front| front.read(cx).field());
        field.is_some_and(|field| field.read(cx).input_bounds().size.height > px(0.))
    })
}

fn check_first_conflict_in_sight(
    cx: &mut TestAppContext,
    width: f32,
    height: f32,
    with_panel: bool,
    expects_three: bool,
) {
    check_first_conflict(cx, (width, height), with_panel, expects_three, false);
}

fn check_first_conflict(
    cx: &mut TestAppContext,
    room: (f32, f32),
    with_panel: bool,
    expects_three: bool,
    is_open_before: bool,
) {
    let (mut bench, file) = stands_at_the_first_conflict(cx, room, with_panel, is_open_before);
    let what = format!("the first conflict in sight at {room:?}, panel={with_panel}");
    comes_in_sight(&mut bench, &file, expects_three, &what);
}

fn stands_at_the_first_conflict(
    cx: &mut TestAppContext,
    (width, height): (f32, f32),
    with_panel: bool,
    is_open_before: bool,
) -> (Bench<'_>, PathBuf) {
    let (shell, cx) = open(cx, None);
    let mut bench = late_conflict(&shell, cx);
    bench.cx.simulate_resize(size(px(width), px(height)));
    bench
        .desk
        .cockpit
        .update(bench.cx, |cockpit, cx| match with_panel {
            true => cockpit.show_panel(PanelTab::Changes, cx),
            false if cockpit.panel_shown() => cockpit.toggle_panel(cx),
            false => {}
        });
    let file = bench.desk.repo.root.join(FILE);
    let page: Entity<CodePage> = bench.page.clone();
    let opens = |bench: &mut Bench| {
        bench.desk.cockpit.update(bench.cx, |cockpit, cx| {
            cockpit.open_at(file.clone(), None, cx);
        });
    };
    if is_open_before {
        opens(&mut bench);
        wait_until(bench.cx, "the file to be drawn", |cx| is_drawn(&page, cx));
    }
    bench.acts(GitAction::MergeHere("theirs".to_owned()));
    bench
        .desk
        .wait_for(bench.cx, "the merge", |view| view.merging.is_some());
    if !is_open_before {
        opens(&mut bench);
    }
    if !with_panel {
        bench.desk.cockpit.update(bench.cx, |cockpit, cx| {
            if cockpit.panel_shown() {
                cockpit.toggle_panel(cx);
            }
        });
    }
    let wanted = Stage {
        at: 0,
        settled: 0,
        places: 1,
    };
    wait_until(bench.cx, "the first conflict", |cx| {
        page.read_with(cx, |page, cx| {
            page.front().and_then(|front| front.read(cx).stage()) == Some(wanted)
        })
    });
    wait_until(bench.cx, "the bar of the merge", |cx| {
        cx.update(|window, _| window.try_find(ids::MERGE_BAR).is_some())
    });
    (bench, file)
}

fn comes_in_sight(bench: &mut Bench<'_>, file: &Path, expects_three: bool, what: &str) {
    let (page, key) = (bench.page.clone(), format!("{}#0", file.display()));
    wait_and_tell(bench.cx, what, |cx| {
        cx.update(|window, cx| out_of_sight(&page, &key, expects_three, window, cx))
    });
}

#[gpui_kit::test]
fn a_narrow_window_without_panel_opens_the_first_conflict_in_three_ways_too(
    cx: &mut TestAppContext,
) {
    check_first_conflict_in_sight(cx, 880., 678., false, true);
}

#[gpui_kit::test]
fn a_medium_window_with_panel_keeps_the_first_conflict_buttons_in_sight(cx: &mut TestAppContext) {
    check_first_conflict_in_sight(cx, 1000., 744., true, false);
}

#[gpui_kit::test]
fn a_file_that_was_open_when_the_merge_began_keeps_the_first_buttons_in_sight(
    cx: &mut TestAppContext,
) {
    check_first_conflict(cx, (1000., 744.), true, false, true);
}

#[gpui_kit::test]
fn a_window_that_grew_and_shrank_keeps_the_first_buttons_in_sight(cx: &mut TestAppContext) {
    let (mut bench, file) = stands_at_the_first_conflict(cx, (1000., 744.), true, false);
    comes_in_sight(&mut bench, &file, false, "the first conflict at first");
    for height in [900., 744., 800., 744.] {
        bench.cx.simulate_resize(size(px(1000.), px(height)));
        let what = format!("the first conflict in a window {height} high");
        comes_in_sight(&mut bench, &file, false, &what);
    }
}

#[gpui_kit::test]
fn a_medium_window_without_panel_opens_the_first_conflict_in_three_ways(cx: &mut TestAppContext) {
    check_first_conflict_in_sight(cx, 1000., 700., false, true);
}

fn cut_on_top(page: &Entity<CodePage>, cx: &App) -> Option<String> {
    let field = page.read(cx).front()?.read(cx).field()?.read(cx);
    let edge = field.input_bounds().top() - OVER_THE_TEXT;
    (0..200).find_map(|line| {
        let row = field.row_bounds(line)?;
        let is_cut = row.top() < edge - px(0.5) && row.bottom() > edge + px(0.5);
        is_cut.then(|| format!("line {} {row:?} is cut at {edge:?}", line + 1))
    })
}

#[gpui_kit::test]
fn the_first_line_of_a_result_is_never_cut(cx: &mut TestAppContext) {
    let (mut bench, file) = stands_at_the_first_conflict(cx, (880., 678.), false, false);
    for height in [678., 684., 691., 700., 707.] {
        bench.cx.simulate_resize(size(px(880.), px(height)));
        let what = format!("the first conflict in a window {height} high");
        comes_in_sight(&mut bench, &file, true, &what);
        let page = bench.page.clone();
        wait_and_tell(bench.cx, "a whole first line", |cx| {
            cx.update(|_, cx| cut_on_top(&page, cx))
        });
    }
}

#[gpui_kit::test]
fn the_end_of_a_merge_never_stands_alone_in_its_row(cx: &mut TestAppContext) {
    let (bench, _) = stands_at_the_first_conflict(cx, (1060., 744.), true, false);
    for tongue in [Tongue::English, Tongue::Russian, Tongue::Kazakh] {
        let _here = here(tongue);
        frame(bench.cx);
        frame(bench.cx);
        bench.cx.update(|window, _| {
            let of = |id: &'static str| window.find(id).bounds();
            let (asks, ends) = (of(ids::MERGE_ASK), of(ids::MERGE_FINISH));
            let (gives_up, count) = (of(ids::MERGE_GIVE_UP), of(ids::MERGE_SETTLED));
            assert!(
                (asks.center().y - ends.center().y).abs() < px(1.),
                "{tongue:?}: {asks:?} {ends:?} {:?} {:?}",
                of(ids::MERGE_BAR),
                window.try_find(ids::MERGE_NEXT_FILE).is_some()
            );
            assert!(
                (gives_up.center().y - count.center().y).abs() < px(3.),
                "{tongue:?}: {gives_up:?} {count:?}"
            );
        });
    }
}

#[gpui_kit::test]
fn the_ways_out_of_a_merge_stand_in_one_row_where_they_fit(cx: &mut TestAppContext) {
    for width in [880., 1000.] {
        let (bench, _) = stands_at_the_first_conflict(cx, (width, 744.), false, false);
        for tongue in [Tongue::English, Tongue::Russian] {
            let _here = here(tongue);
            frame(bench.cx);
            frame(bench.cx);
            bench.cx.update(|window, _| {
                let onwards = window.try_find(ids::MERGE_NEXT_FILE);
                let others = [ids::MERGE_ASK, ids::MERGE_FINISH].map(|id| window.find(id));
                let gives_up = window.find(ids::MERGE_GIVE_UP).bounds();
                for other in others.into_iter().chain(onwards) {
                    let other = other.bounds();
                    let apart = (gives_up.center().y - other.center().y).abs();
                    assert!(apart < px(1.), "{tongue:?} {width}: {gives_up:?} {other:?}");
                }
            });
        }
    }
}
