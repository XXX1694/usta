use std::fs;

use ade_core::{AgentKind, Project};
use ade_ui::cockpit::{CenterView, Choices};
use ade_ui::terminal::TerminalView;
use gpui_kit::component::input::RopeExt as _;
use gpui_kit::{Entity, Modifiers, Pixels, Point, TestAppContext, VisualTestContext};

use crate::support::{cockpit, frame, open, use_plain_shell, wait_until};

const TOLD: &str = "lib/total.dart:2 lib/none.dart:3";

fn row_of(view: &Entity<TerminalView>, words: &str, cx: &mut VisualTestContext) -> Option<usize> {
    let screen = view.read_with(cx, |view, _| view.screen_text())?;
    screen.lines().position(|line| line.trim_end() == words)
}

fn cell(
    view: &Entity<TerminalView>,
    row: usize,
    column: usize,
    cx: &mut VisualTestContext,
) -> Point<Pixels> {
    view.read_with(cx, |view, _| view.cell_bounds(row, column).center())
}

fn underlined(view: &Entity<TerminalView>, cx: &mut VisualTestContext) -> Vec<[usize; 3]> {
    view.read_with(cx, |view, _| {
        let rows = view.underlined().iter();
        rows.map(|cells| [cells.row, cells.start, cells.end])
            .collect()
    })
}

#[gpui_kit::test]
fn a_path_in_the_terminal_is_underlined_and_opened_with_the_command_key(cx: &mut TestAppContext) {
    let folder = tempfile::tempdir().unwrap();
    let root = folder.path().canonicalize().unwrap();
    fs::create_dir(root.join("lib")).unwrap();
    fs::write(root.join("lib/total.dart"), "one\ntwo\nthree\n").unwrap();
    let (shell, cx) = open(cx, None);
    use_plain_shell(&shell, cx);
    let cockpit = cockpit(&shell, cx);
    let session = cx.update(|window, cx| {
        cockpit.update(cx, |cockpit, cx| {
            let project = cockpit.register_project(Project::new("harbor_app", &root), cx);
            cockpit.start_session(project, Choices::default().of(AgentKind::Shell), window, cx)
        })
    });
    let session = session.unwrap();
    let view = cockpit.read_with(cx, |cockpit, cx| {
        let terminals = cockpit.terminals().read(cx);
        terminals.active(session).unwrap().view.clone()
    });
    wait_until(cx, "the shell to start", |cx| {
        view.read_with(cx, |view, _| view.is_running())
    });
    view.update(cx, |view, cx| {
        view.type_text(&format!("clear; printf '%s\\n' '{TOLD}'\n"), cx);
    });
    wait_until(cx, "the words", |cx| row_of(&view, TOLD, cx).is_some());
    frame(cx);
    let row = row_of(&view, TOLD, cx).unwrap();
    let (known, unknown) = (cell(&view, row, 3, cx), cell(&view, row, 20, cx));

    cx.simulate_mouse_move(known, None, Modifiers::none());
    frame(cx);
    assert!(underlined(&view, cx).is_empty(), "only with the key held");
    cx.simulate_mouse_move(known, None, Modifiers::command());
    wait_until(cx, "the line under the path", |cx| {
        underlined(&view, cx) == [[row, 0, 16]]
    });
    cx.simulate_mouse_move(unknown, None, Modifiers::command());
    frame(cx);
    assert!(underlined(&view, cx).is_empty(), "there is no such file");

    cx.simulate_click(known, Modifiers::command());
    let page = shell.read_with(cx, |shell, _| shell.code().clone());
    let file = root.join("lib/total.dart");
    wait_until(cx, "the file at its line", |cx| {
        page.read_with(cx, |page, cx| {
            let front = page.front().map(|front| front.read(cx));
            let front = front.filter(|front| front.path() == file);
            let field = front.and_then(|front| front.field());
            field.is_some_and(|field| {
                let field = field.read(cx);
                let (place, _) = field.selections()[0].clone();
                field.text().offset_to_point(place.start).row == 1
            })
        })
    });
    let view = cockpit.read_with(cx, |cockpit, _| cockpit.view());
    assert_eq!(view, CenterView::Code);
}
