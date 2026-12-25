use ade_files::Choice;
use ade_words as say;
use gpui_kit::assets::IconName;
use gpui_kit::{Action, AnyWindowHandle, App, Context, Entity, KeyBinding, Window, actions};

use super::command::command;
use super::lines::asks_by;
use super::{Command, on};
use crate::closed::Part;
use crate::cockpit::CenterView;
use crate::command_palette::asked::Sign;
use crate::editor::page::CodePage;
use crate::editor::{AT_A_PLACE, ON_THE_PAGE};
use crate::shell::Shell;

actions!(
    usta,
    [
        ToggleCode,
        OpenCodeFile,
        SaveFile,
        CloseFile,
        NextFile,
        PreviousFile,
        NextPlace,
        PreviousPlace,
        TakeMine,
        TakeOther,
        TakeBoth,
        ShowFiles,
        NewCodeFile,
        GoToLine
    ]
);

pub(super) const NEED_A_FILE: [&str; 37] = [
    "usta::PutBackTheChange",
    "usta::SplitCode",
    "usta::JoinCode",
    "usta::CodeToTheLeft",
    "usta::CodeToTheRight",
    "usta::RestartTheServer",
    "usta::PastVersions",
    "usta::FoldHere",
    "usta::OpenTheFold",
    "usta::FoldEverything",
    "usta::OpenEveryFold",
    "usta::FormatOnSave",
    "usta::OpenOutside",
    "usta::StepBack",
    "usta::StepAhead",
    "usta::GiveToTheChat",
    "usta::RenameSymbol",
    "usta::FormatFile",
    "usta::OfferRemedies",
    "usta::OfferWords",
    "usta::FindTheReferences",
    "usta::SymbolsHere",
    "usta::SymbolsOfTheProject",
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

pub const BEHIND_CODE: [&str; 51] = [
    "usta::PutBackTheChange",
    "usta::ToggleCode",
    "usta::OpenCodeFile",
    "usta::SaveFile",
    "usta::CloseFile",
    "usta::NextFile",
    "usta::PreviousFile",
    "usta::NextPlace",
    "usta::PreviousPlace",
    "usta::TakeMine",
    "usta::TakeOther",
    "usta::TakeBoth",
    "usta::ShowFiles",
    "usta::NewCodeFile",
    "usta::GoToLine",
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
    "usta::GoToTheDefinition",
    "usta::FindTheReferences",
    "usta::SymbolsHere",
    "usta::SymbolsOfTheProject",
    "usta::OfferRemedies",
    "usta::OfferWords",
    "usta::RenameSymbol",
    "usta::FormatFile",
    "usta::FindInProject",
    "usta::GiveToTheChat",
    "usta::FollowTheAgent",
    "usta::StepBack",
    "usta::StepAhead",
    "usta::OpenOutside",
    "usta::FormatOnSave",
    "usta::FoldHere",
    "usta::OpenTheFold",
    "usta::FoldEverything",
    "usta::OpenEveryFold",
    "usta::SplitCode",
    "usta::JoinCode",
    "usta::CodeToTheLeft",
    "usta::CodeToTheRight",
    "usta::RestartTheServer",
    "usta::PastVersions",
];

pub(super) fn commands() -> Vec<Command> {
    let code = Some(Part::Code);
    vec![
        command(
            code,
            say::commands::code,
            IconName::Code,
            say::commands::code_also,
            || Box::new(ToggleCode),
        ),
        command(
            code,
            say::commands::open_code_file,
            IconName::File,
            say::commands::open_code_file_also,
            || Box::new(OpenCodeFile),
        ),
        command(
            code,
            say::commands::files,
            IconName::Folder,
            say::commands::files_also,
            || Box::new(ShowFiles),
        ),
        command(
            code,
            say::commands::new_code_file,
            IconName::Plus,
            say::commands::new_code_file_also,
            || Box::new(NewCodeFile),
        ),
        command(
            code,
            say::commands::go_to_line,
            IconName::ArrowRight,
            say::commands::go_to_line_also,
            || Box::new(GoToLine),
        ),
    ]
}

pub(super) fn bindings() -> Vec<KeyBinding> {
    let here = Some(ON_THE_PAGE);
    let at_a_place = Some(AT_A_PLACE);
    vec![
        KeyBinding::new("cmd-e", ToggleCode, None),
        KeyBinding::new("cmd-s", SaveFile, here),
        KeyBinding::new("cmd-w", CloseFile, here),
        KeyBinding::new("cmd-shift-]", NextFile, here),
        KeyBinding::new("cmd-shift-[", PreviousFile, here),
        KeyBinding::new("ctrl-g", GoToLine, here),
        KeyBinding::new("f8", NextPlace, here),
        KeyBinding::new("shift-f8", PreviousPlace, here),
        KeyBinding::new("alt-1", TakeMine, at_a_place),
        KeyBinding::new("alt-2", TakeOther, at_a_place),
        KeyBinding::new("alt-3", TakeBoth, at_a_place),
    ]
}

pub(super) fn on_the_page<A: Action>(
    shell: &Entity<Shell>,
    handle: AnyWindowHandle,
    cx: &mut App,
    run: impl Fn(&mut CodePage, &mut Window, &mut Context<CodePage>) + 'static,
) {
    on::<A>(shell, handle, cx, move |shell, window, cx| {
        let page = shell.read(cx).code().clone();
        page.update(cx, |page, cx| run(page, window, cx));
    });
}

fn shows_the_sidebar(shell: &Entity<Shell>, cx: &mut App) {
    let cockpit = shell.read(cx).cockpit().clone();
    cockpit.update(cx, |cockpit, cx| cockpit.show_sidebar(cx));
}

pub(super) fn bind(shell: &Entity<Shell>, handle: AnyWindowHandle, cx: &mut App) {
    on::<ToggleCode>(shell, handle, cx, |shell, window, cx| {
        let (cockpit, page, session) = {
            let shell = shell.read(cx);
            let (cockpit, session) = (shell.cockpit().clone(), shell.session().clone());
            (cockpit, shell.code().clone(), session)
        };
        cockpit.update(cx, |cockpit, cx| cockpit.toggle_code(cx));
        if cockpit.read(cx).view() == CenterView::Code {
            page.update(cx, |page, cx| page.takes_the_keyboard(window, cx));
        } else if cockpit.read(cx).shown_session().is_some() {
            session.update(cx, |session, cx| session.focus_composer(window, cx));
        }
    });
    on::<ShowFiles>(shell, handle, cx, |shell, window, cx| {
        shows_the_sidebar(shell, cx);
        let sidebar = shell.read(cx).sidebar().clone();
        sidebar.update(cx, |sidebar, cx| sidebar.focus_files(window, cx));
    });
    on::<NewCodeFile>(shell, handle, cx, |shell, window, cx| {
        shows_the_sidebar(shell, cx);
        let sidebar = shell.read(cx).sidebar().clone();
        sidebar.update(cx, |sidebar, cx| {
            sidebar.focus_files(window, cx);
            let files = sidebar.files().clone();
            files.update(cx, |files, cx| files.names_a_new_here(false, window, cx));
        });
    });
    on::<GoToLine>(shell, handle, cx, |shell, window, cx| {
        asks_by(Sign::Line, shell, window, cx);
    });
    on_the_page::<OpenCodeFile>(shell, handle, cx, CodePage::asks_for_a_file);
    on_the_page::<SaveFile>(shell, handle, cx, CodePage::save_by_key);
    on_the_page::<CloseFile>(shell, handle, cx, CodePage::close_the_front);
    on_the_page::<NextFile>(shell, handle, cx, |page, window, cx| {
        page.step(1, window, cx);
    });
    on_the_page::<PreviousFile>(shell, handle, cx, |page, window, cx| {
        page.step(-1, window, cx);
    });
    on_the_page::<NextPlace>(shell, handle, cx, |page, _, cx| page.goes_to_a_place(1, cx));
    on_the_page::<PreviousPlace>(shell, handle, cx, |page, _, cx| {
        page.goes_to_a_place(-1, cx);
    });
    on_the_page::<TakeMine>(shell, handle, cx, |page, window, cx| {
        page.answers_here(Choice::Ours, window, cx);
    });
    on_the_page::<TakeOther>(shell, handle, cx, |page, window, cx| {
        page.answers_here(Choice::Theirs, window, cx);
    });
    on_the_page::<TakeBoth>(shell, handle, cx, |page, window, cx| {
        page.answers_here(Choice::Both, window, cx);
    });
}
