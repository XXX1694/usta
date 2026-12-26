use ade_words as say;
use gpui_kit::assets::IconName;
use gpui_kit::{AnyWindowHandle, App, Entity, KeyBinding, actions};

use super::Command;
use super::code::on_the_page;
use super::command::command;
use crate::closed::Part;
use crate::editor::ON_THE_PAGE;
use crate::editor::page::{CodePage, Side};
use crate::shell::Shell;

actions!(
    usta,
    [
        SplitCode,
        JoinCode,
        CodeToTheLeft,
        CodeToTheRight,
        RestartTheServer,
        PastVersions,
        PutBackTheChange
    ]
);

pub(super) fn commands() -> Vec<Command> {
    let code = Some(Part::Code);
    vec![
        command(
            code,
            say::commands::split_code,
            IconName::Columns2,
            say::commands::split_code_also,
            || Box::new(SplitCode),
        ),
        command(
            code,
            say::commands::join_code,
            IconName::Square,
            say::commands::split_code_also,
            || Box::new(JoinCode),
        ),
        command(
            code,
            say::commands::code_to_the_left,
            IconName::ArrowLeft,
            say::commands::split_code_also,
            || Box::new(CodeToTheLeft),
        ),
        command(
            code,
            say::commands::code_to_the_right,
            IconName::ArrowRight,
            say::commands::split_code_also,
            || Box::new(CodeToTheRight),
        ),
        command(
            code,
            say::commands::restart_the_server,
            IconName::RefreshCw,
            say::commands::restart_the_server_also,
            || Box::new(RestartTheServer),
        ),
        command(
            code,
            say::commands::past_versions,
            IconName::Undo2,
            say::commands::past_versions_also,
            || Box::new(PastVersions),
        ),
        command(
            code,
            say::commands::put_back_the_change,
            IconName::Undo2,
            say::commands::put_back_the_change_also,
            || Box::new(PutBackTheChange),
        ),
    ]
}

pub(super) fn bindings() -> Vec<KeyBinding> {
    let here = Some(ON_THE_PAGE);
    vec![
        KeyBinding::new("cmd-\\", SplitCode, here),
        KeyBinding::new("cmd-shift-\\", JoinCode, here),
        KeyBinding::new("cmd-alt-left", CodeToTheLeft, here),
        KeyBinding::new("cmd-alt-right", CodeToTheRight, here),
        KeyBinding::new("cmd-alt-z", PutBackTheChange, here),
    ]
}

pub(super) fn bind(shell: &Entity<Shell>, handle: AnyWindowHandle, cx: &mut App) {
    on_the_page::<SplitCode>(shell, handle, cx, |page, window, cx| {
        page.splits(window, cx);
    });
    on_the_page::<JoinCode>(shell, handle, cx, |page, _, cx| page.joins(cx));
    on_the_page::<CodeToTheLeft>(shell, handle, cx, |page, window, cx| {
        page.turns_to(Side::Left, window, cx);
    });
    on_the_page::<CodeToTheRight>(shell, handle, cx, |page, window, cx| {
        page.turns_to(Side::Right, window, cx);
    });
    on_the_page::<RestartTheServer>(shell, handle, cx, CodePage::starts_the_server_anew);
    on_the_page::<PastVersions>(shell, handle, cx, CodePage::shows_past_versions);
    on_the_page::<PutBackTheChange>(shell, handle, cx, CodePage::puts_the_change_back_here);
}
