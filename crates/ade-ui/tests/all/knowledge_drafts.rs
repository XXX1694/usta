use std::fs;
use std::path::PathBuf;

use ade_ui::ids;
use ade_ui::project::knowledge::{Act, Fold};
use gpui_kit::test::TestWindowExt;
use gpui_kit::{TestAppContext, VisualTestContext};

use crate::knowledge::{Reader, reader, rewrite, write};
use crate::support::frame;
use crate::support::keys::ALL_OF_IT;
use crate::support::settings::click;

const TEA: &str = "---\ntitle: Tea at four\ndate: 2026-12-25\nstatus: accepted\n---\nAt four.\n";
const RULE: &str = "- Tea at four (.ade/decisions/2026-12-25-tea.md)\n";

fn stands(id: &'static str, cx: &mut VisualTestContext) -> bool {
    cx.update(|window, _| window.try_find(id).is_some())
}

fn makes_a_rule(reader: &Reader, cx: &mut VisualTestContext) {
    let lines = reader.lines(cx);
    let rule = lines
        .iter()
        .find(|line| matches!(line.act, Act::AddRule(_)));
    let rule = rule.expect("a decision can become a rule");
    click(ids::knowledge_row(&rule.id), cx);
    frame(cx);
}

fn a_rule_left_unsaved(cx: &mut TestAppContext) -> (Reader, PathBuf, &mut VisualTestContext) {
    let decided = ".ade/decisions/2026-12-25-tea.md";
    let (reader, cx) = reader(|project, _| drop(write(project, decided, TEA)), cx);
    let file = reader.desk.folder.path().join("CLAUDE.md");
    let cockpit = &reader.desk.cockpit;
    cockpit.update(cx, |cockpit, cx| cockpit.look_at_decisions(cx));
    frame(cx);
    reader.unfold(Fold::Decisions, cx);
    reader.press("Tea at four", cx);
    makes_a_rule(&reader, cx);
    click(ids::KNOWLEDGE_BACK, cx);
    frame(cx);
    assert!(!file.exists());
    (reader, file, cx)
}

fn seen_anew(reader: &Reader, cx: &mut VisualTestContext) {
    let view = &reader.desk.view;
    view.update(cx, |view, cx| view.look_at_knowledge(cx));
    frame(cx);
}

#[gpui_kit::test]
fn words_not_saved_come_back_and_never_go_over_a_change_from_outside(cx: &mut TestAppContext) {
    let (reader, cx) = reader(|project, _| drop(write(project, "CLAUDE.md", "One.\n")), cx);
    let file = reader.desk.folder.path().join("CLAUDE.md");
    reader.press("CLAUDE.md", cx);
    rewrite("Mine.\n", cx);
    click(ids::KNOWLEDGE_BACK, cx);
    frame(cx);
    fs::write(&file, "Theirs.\n").unwrap();
    reader.press("CLAUDE.md", cx);
    cx.update(|window, _| assert!(window.try_find(ids::KNOWLEDGE_NOTE).is_some()));
    click(ids::KNOWLEDGE_SAVE, cx);
    frame(cx);
    assert_eq!(fs::read_to_string(&file).unwrap(), "Theirs.\n");

    fs::remove_file(&file).unwrap();
    click(ids::KNOWLEDGE_MINE, cx);
    frame(cx);
    assert_eq!(fs::read_to_string(&file).unwrap(), "Mine.\n");
}

#[gpui_kit::test]
fn a_rule_not_saved_never_goes_over_a_file_that_came_meanwhile(cx: &mut TestAppContext) {
    let (reader, file, cx) = a_rule_left_unsaved(cx);
    let theirs = "# Harbor\n\nRun the tests.\n";
    fs::write(&file, theirs).unwrap();
    seen_anew(&reader, cx);
    reader.press("CLAUDE.md", cx);
    assert!(stands(ids::KNOWLEDGE_DROP, cx), "the rule is back");
    click(ids::KNOWLEDGE_SAVE, cx);
    frame(cx);
    assert_eq!(fs::read_to_string(&file).unwrap(), theirs);
    assert!(stands(ids::KNOWLEDGE_THEIRS, cx), "the person is asked");

    click(ids::KNOWLEDGE_MINE, cx);
    frame(cx);
    assert_eq!(fs::read_to_string(&file).unwrap(), RULE);
}

#[gpui_kit::test]
fn a_rule_made_twice_is_one_line(cx: &mut TestAppContext) {
    let (reader, file, cx) = a_rule_left_unsaved(cx);
    makes_a_rule(&reader, cx);
    assert!(stands(ids::KNOWLEDGE_DROP, cx), "the first one is back");
    click(ids::KNOWLEDGE_SAVE, cx);
    frame(cx);
    assert_eq!(fs::read_to_string(&file).unwrap(), RULE);
}

#[gpui_kit::test]
fn words_thrown_away_do_not_come_back(cx: &mut TestAppContext) {
    let (reader, file, cx) = a_rule_left_unsaved(cx);
    let theirs = "# Harbor\n";
    fs::write(&file, theirs).unwrap();
    seen_anew(&reader, cx);
    reader.press("CLAUDE.md", cx);
    click(ids::KNOWLEDGE_DROP, cx);
    frame(cx);
    assert!(!stands(ids::KNOWLEDGE_DROP, cx) && !stands(ids::KNOWLEDGE_NOTE, cx));
    click(ids::KNOWLEDGE_BACK, cx);
    frame(cx);
    reader.press("CLAUDE.md", cx);
    assert!(!stands(ids::KNOWLEDGE_DROP, cx), "nothing waits any more");
    rewrite("Mine.\n", cx);
    click(ids::KNOWLEDGE_SAVE, cx);
    frame(cx);
    assert_eq!(fs::read_to_string(&file).unwrap(), "Mine.\n");
}

#[gpui_kit::test]
fn a_file_left_while_it_is_written_leaves_no_words_behind(cx: &mut TestAppContext) {
    let (reader, cx) = reader(|project, _| drop(write(project, "CLAUDE.md", "One.\n")), cx);
    let file = reader.desk.folder.path().join("CLAUDE.md");
    let on_disk = || fs::read_to_string(&file).unwrap();
    reader.press("CLAUDE.md", cx);
    rewrite("Two.\n", cx);
    cx.update(|window, cx| {
        window.click(ids::KNOWLEDGE_SAVE, cx);
        window.click(ids::KNOWLEDGE_BACK, cx);
    });
    frame(cx);
    assert_eq!(on_disk(), "Two.\n");
    reader.press("CLAUDE.md", cx);
    assert!(!stands(ids::KNOWLEDGE_DROP, cx), "all of it is saved");

    rewrite("Three.\n", cx);
    cx.update(|window, cx| {
        window.click(ids::KNOWLEDGE_SAVE, cx);
        window.click(ids::KNOWLEDGE_TEXT, cx);
        window.press(ALL_OF_IT, cx);
        window.input("Four.\n", cx);
        window.click(ids::KNOWLEDGE_BACK, cx);
    });
    frame(cx);
    assert_eq!(on_disk(), "Three.\n");
    reader.press("CLAUDE.md", cx);
    assert!(stands(ids::KNOWLEDGE_DROP, cx), "what came after is kept");
    click(ids::KNOWLEDGE_SAVE, cx);
    frame(cx);
    assert_eq!(on_disk(), "Four.\n", "my own write is no quarrel");
}
