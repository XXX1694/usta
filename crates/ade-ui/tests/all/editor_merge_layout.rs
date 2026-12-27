use std::sync::Arc;

use ade_ui::cockpit::{GitAction, PanelTab};
use ade_ui::editor::document::Stage;
use ade_ui::editor::page::CodePage;
use ade_ui::{Shell, ids, shortcuts};
use ade_words::{self as say, Tongue, here};
use gpui_kit::component::ActiveTheme as _;
use gpui_kit::test::TestWindowExt as _;
use gpui_kit::{
    App, Entity, FontFeatures, FontWeight, Pixels, SharedString, TestAppContext, VisualTestContext,
    Window, px, size,
};

use crate::editor_merge::{Bench, two_branches};
use crate::support::repo::lines;
use crate::support::review::{FILE, desk};
use crate::support::{frame, open, wait_until};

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
        cockpit.show_sidebar(cx);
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
        cockpit.show_sidebar(cx);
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

fn check_first_conflict_in_sight(
    cx: &mut TestAppContext,
    width: f32,
    height: f32,
    with_panel: bool,
    expects_three: bool,
) {
    let (shell, cx) = open(cx, None);
    let mut bench = late_conflict(&shell, cx);
    bench.cx.simulate_resize(size(px(width), px(height)));
    bench.desk.cockpit.update(bench.cx, |cockpit, cx| {
        cockpit.show_sidebar(cx);
        if with_panel {
            cockpit.show_panel(PanelTab::Changes, cx);
        }
    });
    bench.acts(GitAction::MergeHere("theirs".to_owned()));
    bench
        .desk
        .wait_for(bench.cx, "the merge", |view| view.merging.is_some());
    let file = bench.desk.repo.root.join(FILE);
    bench.desk.cockpit.update(bench.cx, |cockpit, cx| {
        cockpit.open_at(file.clone(), None, cx);
    });
    let page: Entity<CodePage> = bench.page.clone();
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
    for _ in 0..4 {
        frame(bench.cx);
    }
    let key = format!("{}#0", file.display());
    bench.cx.update(|window, cx| {
        let field = page.read(cx).front().unwrap().read(cx).field().unwrap();
        let viewport = field.read(cx).input_bounds();
        let line = field.read(cx).row_bounds(149).unwrap();
        assert!(
            line.top() >= viewport.top() && line.bottom() <= viewport.bottom(),
            "{width}x{height} panel={with_panel}: line {line:?} not in {viewport:?}"
        );
        if expects_three {
            assert!(window.try_find(ids::MERGE_THREE).is_some());
            let seen = window.viewport_size();
            for id in [ids::MERGE_MINE, ids::MERGE_THEIRS, ids::MERGE_BOTH] {
                let button = window.find(id).bounds();
                assert!(
                    button.top() >= px(0.)
                        && button.bottom() <= seen.height
                        && button.left() >= px(0.)
                        && button.right() <= seen.width,
                    "{width}x{height} three {id}: {button:?} not in {seen:?}"
                );
            }
        } else {
            for part in ["mine", "other", "both"] {
                let button = window.find(ids::code_site(&key, part)).bounds();
                assert!(
                    button.top() >= viewport.top() && button.bottom() <= viewport.bottom(),
                    "{width}x{height} panel={with_panel} {part}: {button:?} not in {viewport:?}"
                );
            }
        }
    });
}

#[gpui_kit::test]
fn a_narrow_window_opens_the_first_conflict_with_its_buttons_in_sight(cx: &mut TestAppContext) {
    check_first_conflict_in_sight(cx, 880., 640., false, false);
}

#[gpui_kit::test]
fn a_medium_window_with_panel_keeps_the_first_conflict_buttons_in_sight(cx: &mut TestAppContext) {
    check_first_conflict_in_sight(cx, 1000., 700., true, false);
}

#[gpui_kit::test]
fn a_medium_window_without_panel_opens_the_first_conflict_in_three_ways(cx: &mut TestAppContext) {
    check_first_conflict_in_sight(cx, 1000., 700., false, true);
}
