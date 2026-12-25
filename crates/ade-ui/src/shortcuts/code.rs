use ade_words as say;
use gpui_kit::assets::IconName;
use gpui_kit::{Action, AnyWindowHandle, App, Context, Entity, KeyBinding, Window, actions};

use super::command::command;
use super::{Command, on};
use crate::closed::Part;
use crate::cockpit::CenterView;
use crate::editor::ON_THE_PAGE;
use crate::editor::page::CodePage;
use crate::shell::Shell;

actions!(
    usta,
    [
        ToggleCode,
        OpenCodeFile,
        SaveFile,
        CloseFile,
        NextFile,
        PreviousFile
    ]
);

pub const BEHIND_CODE: [&str; 6] = [
    "usta::ToggleCode",
    "usta::OpenCodeFile",
    "usta::SaveFile",
    "usta::CloseFile",
    "usta::NextFile",
    "usta::PreviousFile",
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
    vec![
        KeyBinding::new("cmd-e", ToggleCode, None),
        KeyBinding::new("cmd-s", SaveFile, here),
        KeyBinding::new("cmd-w", CloseFile, here),
        KeyBinding::new("cmd-shift-]", NextFile, here),
        KeyBinding::new("cmd-shift-[", PreviousFile, here),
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
}
