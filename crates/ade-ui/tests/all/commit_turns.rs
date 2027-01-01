use ade_core::{AgentKind, TraceKind};
use ade_ui::ids;
use gpui_kit::TestAppContext;

use crate::commit_described::{DESCRIBED, NAMED, TASK, committed, proposed, turn};
use crate::support::pointer::bounds;
use crate::support::review::{FILE, desk};
use crate::support::settings::click;
use crate::support::{frame, open};

const BELLS: &str = "bells.txt";
const COUNT: &str = "Count the bells of the harbor.";
const COUNTED: &str = "The bells of the harbor are counted once.";
const GREETS: &str = "The notes of the harbor greet a guest who comes at night.";
const ALSO: &str = "Name the bell of the harbor in the notes too.";
const NAMES: &str = "The notes name the bell of the harbor too.";

#[gpui_kit::test]
fn a_turn_whose_edits_are_gone_does_not_name_the_commit(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let desk = desk(&shell, cx);
    let steps = [
        (TraceKind::Prompt, COUNT),
        (TraceKind::FileEdit, BELLS),
        (TraceKind::Message, COUNTED),
        (TraceKind::Prompt, TASK),
        (TraceKind::FileEdit, BELLS),
        (TraceKind::FileEdit, FILE),
        (TraceKind::Message, GREETS),
        (TraceKind::Prompt, ALSO),
        (TraceKind::FileEdit, FILE),
        (TraceKind::Message, NAMES),
    ];
    turn(&shell, &desk, AgentKind::Shell, &steps, cx);
    let view = desk.edit(cx);
    let changed: Vec<&str> = view.files.iter().map(|file| file.path.as_str()).collect();
    assert_eq!(changed, [FILE], "the bells are as they were");
    let words = proposed(&desk, cx).unwrap();
    assert_eq!(words.subject, DESCRIBED);
    assert_eq!(words.request.as_deref(), Some(TASK));
    assert!(bounds(cx, ids::CHANGES_ADD_THE_REQUEST).is_some());
    click(ids::CHANGES_ADD_THE_REQUEST, cx);
    frame(cx);
    assert_eq!(committed(&desk, cx), format!("{DESCRIBED}\n\n{TASK}"));
}

#[gpui_kit::test]
fn of_two_turns_whose_edits_are_in_the_commit_the_first_names_it(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let desk = desk(&shell, cx);
    let steps = [
        (TraceKind::Prompt, TASK),
        (TraceKind::FileEdit, FILE),
        (TraceKind::Message, GREETS),
        (TraceKind::Prompt, ALSO),
        (TraceKind::FileEdit, FILE),
        (TraceKind::Message, NAMES),
    ];
    turn(&shell, &desk, AgentKind::Shell, &steps, cx);
    desk.edit(cx);
    let words = proposed(&desk, cx).unwrap();
    assert_eq!(words.request.as_deref(), Some(TASK));
    assert_eq!(committed(&desk, cx), DESCRIBED);
}

#[gpui_kit::test]
fn edits_that_are_not_in_the_commit_leave_its_name_to_the_first_request(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let desk = desk(&shell, cx);
    let steps = [
        (TraceKind::Prompt, TASK),
        (TraceKind::FileEdit, BELLS),
        (TraceKind::Message, COUNTED),
        (TraceKind::Prompt, ALSO),
        (TraceKind::FileEdit, BELLS),
        (TraceKind::Message, NAMES),
    ];
    turn(&shell, &desk, AgentKind::Shell, &steps, cx);
    desk.edit(cx);
    let words = proposed(&desk, cx).unwrap();
    assert_eq!(words.subject, NAMED);
    assert_eq!(words.request, None, "the line says it all");
    assert_eq!(committed(&desk, cx), NAMED);
}

#[gpui_kit::test]
fn a_file_of_the_same_name_in_another_folder_is_another_file(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let desk = desk(&shell, cx);
    let elsewhere = desk.repo.root.join("other").join(FILE);
    let here = desk.repo.root.join(FILE);
    let (elsewhere, here) = (elsewhere.to_string_lossy(), here.to_string_lossy());
    let steps = [
        (TraceKind::Prompt, COUNT),
        (TraceKind::FileEdit, &*elsewhere),
        (TraceKind::Message, COUNTED),
        (TraceKind::Prompt, TASK),
        (TraceKind::FileEdit, &*here),
        (TraceKind::Message, GREETS),
    ];
    turn(&shell, &desk, AgentKind::Shell, &steps, cx);
    let view = desk.edit(cx);
    let changed: Vec<&str> = view.files.iter().map(|file| file.path.as_str()).collect();
    assert_eq!(changed, [FILE], "nothing of the other folder is changed");
    let words = proposed(&desk, cx).unwrap();
    assert_eq!(words.subject, DESCRIBED);
    assert_eq!(words.request.as_deref(), Some(TASK));
    assert_eq!(committed(&desk, cx), DESCRIBED);
}
