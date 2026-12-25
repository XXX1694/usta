use ade_files::Choice;
use ade_words as say;
use gpui_kit::assets::IconName;
use gpui_kit::{Action, AnyWindowHandle, App, Context, Entity, KeyBinding, Window, actions};

use super::command::command;
use super::{Command, on};
use crate::closed::Part;
use crate::cockpit::CenterView;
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
        TakeBoth
    ]
);

pub const BEHIND_CODE: [&str; 11] = [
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
        KeyBinding::new("f8", NextPlace, here),
        KeyBinding::new("shift-f8", PreviousPlace, here),
        KeyBinding::new("alt-1", TakeMine, at_a_place),
        KeyBinding::new("alt-2", TakeOther, at_a_place),
        KeyBinding::new("alt-3", TakeBoth, at_a_place),
    ]
}

fn on_the_page<A: Action>(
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
    on_the_page::<OpenCodeFile>(shell, handle, cx, CodePage::asks_for_a_file);
    on_the_page::<SaveFile>(shell, handle, cx, CodePage::save);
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
