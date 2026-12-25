use ade_words as say;
use gpui_kit::assets::IconName;
use gpui_kit::{AnyWindowHandle, App, Entity, KeyBinding, actions};

use super::Command;
use super::code::on_the_page;
use super::command::command;
use crate::closed::Part;
use crate::editor::ON_THE_PAGE;
use crate::editor::lines::Way;
use crate::shell::Shell;

actions!(
    usta,
    [
        MoveLineUp,
        MoveLineDown,
        DoubleLineUp,
        DoubleLineDown,
        RemoveLine,
        RemarkLines,
        ChooseNextSame,
        ChooseEverySame,
        FindInFile,
        FindNext,
        ReplaceInFile,
        GoToTheDefinition
    ]
);

pub(super) const NEED_A_FILE: [&str; 14] = [
    "usta::GoToTheDefinition",
    "usta::MoveLineUp",
    "usta::MoveLineDown",
    "usta::DoubleLineUp",
    "usta::DoubleLineDown",
    "usta::RemoveLine",
    "usta::RemarkLines",
    "usta::ChooseNextSame",
    "usta::ChooseEverySame",
    "usta::FindInFile",
    "usta::FindNext",
    "usta::ReplaceInFile",
    "usta::GoToLine",
    "usta::SaveFile",
];

pub(super) fn commands() -> Vec<Command> {
    let code = Some(Part::Code);
    let line = |label, icon, also, action| command(code, label, icon, also, action);
    vec![
        line(
            say::commands::find_in_file,
            IconName::Search,
            say::commands::find_in_file_also,
            || Box::new(FindInFile),
        ),
        line(
            say::commands::replace_in_file,
            IconName::Search,
            say::commands::find_in_file_also,
            || Box::new(ReplaceInFile),
        ),
        line(
            say::commands::remark_lines,
            IconName::Code,
            say::commands::lines_also,
            || Box::new(RemarkLines),
        ),
        line(
            say::commands::move_line_up,
            IconName::ArrowUp,
            say::commands::lines_also,
            || Box::new(MoveLineUp),
        ),
        line(
            say::commands::move_line_down,
            IconName::ArrowDown,
            say::commands::lines_also,
            || Box::new(MoveLineDown),
        ),
        line(
            say::commands::double_line,
            IconName::Copy,
            say::commands::lines_also,
            || Box::new(DoubleLineDown),
        ),
        line(
            say::commands::remove_line,
            IconName::X,
            say::commands::lines_also,
            || Box::new(RemoveLine),
        ),
        line(
            say::commands::choose_next_same,
            IconName::Plus,
            say::commands::same_also,
            || Box::new(ChooseNextSame),
        ),
        line(
            say::commands::choose_every_same,
            IconName::Plus,
            say::commands::same_also,
            || Box::new(ChooseEverySame),
        ),
        line(
            say::commands::go_to_definition,
            IconName::ArrowRight,
            say::commands::go_to_definition_also,
            || Box::new(GoToTheDefinition),
        ),
    ]
}

pub(super) fn bindings() -> Vec<KeyBinding> {
    let here = Some(ON_THE_PAGE);
    vec![
        KeyBinding::new("alt-up", MoveLineUp, here),
        KeyBinding::new("alt-down", MoveLineDown, here),
        KeyBinding::new("alt-shift-up", DoubleLineUp, here),
        KeyBinding::new("alt-shift-down", DoubleLineDown, here),
        KeyBinding::new("cmd-shift-k", RemoveLine, here),
        KeyBinding::new("cmd-/", RemarkLines, here),
        KeyBinding::new("cmd-d", ChooseNextSame, here),
        KeyBinding::new("cmd-shift-l", ChooseEverySame, here),
        KeyBinding::new("cmd-f", FindInFile, here),
        KeyBinding::new("cmd-g", FindNext, here),
        KeyBinding::new("cmd-alt-f", ReplaceInFile, here),
        KeyBinding::new("f12", GoToTheDefinition, here),
    ]
}

pub(super) fn bind(shell: &Entity<Shell>, handle: AnyWindowHandle, cx: &mut App) {
    on_the_page::<MoveLineUp>(shell, handle, cx, |page, window, cx| {
        page.shapes(window, cx, |it, window, cx| {
            it.moves_lines(Way::Up, window, cx);
        });
    });
    on_the_page::<MoveLineDown>(shell, handle, cx, |page, window, cx| {
        page.shapes(window, cx, |it, window, cx| {
            it.moves_lines(Way::Down, window, cx);
        });
    });
    on_the_page::<DoubleLineUp>(shell, handle, cx, |page, window, cx| {
        page.shapes(window, cx, |it, window, cx| {
            it.doubles_lines(Way::Up, window, cx);
        });
    });
    on_the_page::<DoubleLineDown>(shell, handle, cx, |page, window, cx| {
        page.shapes(window, cx, |it, window, cx| {
            it.doubles_lines(Way::Down, window, cx);
        });
    });
    on_the_page::<RemoveLine>(shell, handle, cx, |page, window, cx| {
        page.shapes(window, cx, |it, window, cx| it.removes_lines(window, cx));
    });
    on_the_page::<RemarkLines>(shell, handle, cx, |page, window, cx| {
        page.shapes(window, cx, |it, window, cx| it.remarks(window, cx));
    });
    on_the_page::<ChooseNextSame>(shell, handle, cx, |page, window, cx| {
        page.shapes(window, cx, |it, _, cx| it.chooses_the_next_same(cx));
    });
    on_the_page::<ChooseEverySame>(shell, handle, cx, |page, window, cx| {
        page.shapes(window, cx, |it, _, cx| it.chooses_every_same(cx));
    });
    on_the_page::<FindInFile>(shell, handle, cx, |page, window, cx| {
        page.finds(false, window, cx);
    });
    on_the_page::<FindNext>(shell, handle, cx, |page, _, cx| {
        page.goes_to_a_found_place(1, cx);
    });
    on_the_page::<GoToTheDefinition>(shell, handle, cx, |page, window, cx| {
        page.goes_to_the_definition(window, cx);
    });
    on_the_page::<ReplaceInFile>(shell, handle, cx, |page, window, cx| {
        page.finds(true, window, cx);
    });
}
