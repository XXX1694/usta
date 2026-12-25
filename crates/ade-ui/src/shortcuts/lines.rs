use ade_lsp::Lead;
use ade_words as say;
use gpui_kit::assets::IconName;
use gpui_kit::{AnyWindowHandle, App, Entity, KeyBinding, Window, actions};

use super::code::on_the_page;
use super::command::command;
use super::{Command, on};
use crate::closed::Part;
use crate::command_palette::{self, asked::Sign};
use crate::editor::ON_THE_PAGE;
use crate::editor::lines::Way;
use crate::editor::page::CodePage;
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
        GoToTheDefinition,
        FindTheReferences,
        SymbolsHere,
        SymbolsOfTheProject,
        OfferRemedies,
        OfferWords,
        RenameSymbol,
        FormatFile,
        FindInProject,
        GiveToTheChat,
        FollowTheAgent,
        StepBack,
        StepAhead,
        OpenOutside,
        FormatOnSave,
        FoldHere,
        OpenTheFold,
        FoldEverything,
        OpenEveryFold
    ]
);

pub(super) const NEED_A_FILE: [&str; 36] = [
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
        line(
            say::commands::find_references,
            IconName::Search,
            say::commands::find_references_also,
            || Box::new(FindTheReferences),
        ),
        line(
            say::commands::symbols_here,
            IconName::Search,
            say::commands::symbols_also,
            || Box::new(SymbolsHere),
        ),
        line(
            say::commands::symbols_of_the_project,
            IconName::Search,
            say::commands::symbols_also,
            || Box::new(SymbolsOfTheProject),
        ),
        line(
            say::commands::remedies_here,
            IconName::Wrench,
            say::commands::remedies_here_also,
            || Box::new(OfferRemedies),
        ),
        line(
            say::commands::offer_words,
            IconName::Code,
            say::commands::offer_words_also,
            || Box::new(OfferWords),
        ),
        line(
            say::commands::rename_symbol,
            IconName::Replace,
            say::commands::rename_symbol_also,
            || Box::new(RenameSymbol),
        ),
        line(
            say::commands::format_file,
            IconName::Code,
            say::commands::format_file_also,
            || Box::new(FormatFile),
        ),
        line(
            say::commands::format_on_save,
            IconName::Code,
            say::commands::format_file_also,
            || Box::new(FormatOnSave),
        ),
        line(
            say::commands::find_in_project,
            IconName::Search,
            say::commands::find_in_file_also,
            || Box::new(FindInProject),
        ),
        line(
            say::commands::give_to_the_chat,
            IconName::MessageSquare,
            say::commands::give_to_the_chat_also,
            || Box::new(GiveToTheChat),
        ),
        line(
            say::commands::follow_the_agent,
            IconName::Eye,
            say::commands::follow_the_agent_also,
            || Box::new(FollowTheAgent),
        ),
        line(
            say::commands::step_back,
            IconName::ArrowLeft,
            say::commands::step_also,
            || Box::new(StepBack),
        ),
        line(
            say::commands::step_ahead,
            IconName::ArrowRight,
            say::commands::step_also,
            || Box::new(StepAhead),
        ),
        line(
            say::commands::open_outside,
            IconName::ExternalLink,
            say::commands::open_outside_also,
            || Box::new(OpenOutside),
        ),
        line(
            say::commands::fold_here,
            IconName::ChevronRight,
            say::commands::folds_also,
            || Box::new(FoldHere),
        ),
        line(
            say::commands::open_here,
            IconName::ChevronDown,
            say::commands::folds_also,
            || Box::new(OpenTheFold),
        ),
        line(
            say::commands::fold_everything,
            IconName::ChevronRight,
            say::commands::folds_also,
            || Box::new(FoldEverything),
        ),
        line(
            say::commands::open_everything,
            IconName::ChevronDown,
            say::commands::folds_also,
            || Box::new(OpenEveryFold),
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
        KeyBinding::new("cmd-alt-f", FollowTheAgent, here),
        KeyBinding::new("ctrl--", StepBack, here),
        KeyBinding::new("ctrl-shift--", StepAhead, here),
        KeyBinding::new("f12", GoToTheDefinition, here),
        KeyBinding::new("shift-f12", FindTheReferences, here),
        KeyBinding::new("cmd-shift-o", SymbolsHere, here),
        KeyBinding::new("cmd-t", SymbolsOfTheProject, here),
        KeyBinding::new("ctrl-space", OfferWords, here),
        KeyBinding::new("f2", RenameSymbol, here),
        KeyBinding::new("cmd-.", OfferRemedies, here),
        KeyBinding::new("cmd-l", GiveToTheChat, here),
        KeyBinding::new("cmd-alt-[", FoldHere, here),
        KeyBinding::new("cmd-alt-]", OpenTheFold, here),
        KeyBinding::new("cmd-shift-f", FindInProject, None),
        KeyBinding::new("cmd-shift-f", FindInProject, here),
    ]
}

pub(super) fn asks_by(sign: Sign, shell: &Entity<Shell>, window: &mut Window, cx: &mut App) {
    let cockpit = shell.read(cx).cockpit().clone();
    command_palette::open_asking(&cockpit, sign.letter().to_owned(), window, cx);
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
    on_the_page::<FoldHere>(shell, handle, cx, |page, window, cx| {
        page.shapes(window, cx, |it, _, cx| it.folds_here(cx));
    });
    on_the_page::<OpenTheFold>(shell, handle, cx, |page, window, cx| {
        page.shapes(window, cx, |it, _, cx| it.opens_here(cx));
    });
    on_the_page::<FoldEverything>(shell, handle, cx, |page, window, cx| {
        page.shapes(window, cx, |it, _, cx| it.folds_everything(cx));
    });
    on_the_page::<OpenEveryFold>(shell, handle, cx, |page, window, cx| {
        page.shapes(window, cx, |it, _, cx| it.opens_everything(cx));
    });
    on_the_page::<FindInFile>(shell, handle, cx, |page, window, cx| {
        page.finds(false, window, cx);
    });
    on_the_page::<FindNext>(shell, handle, cx, |page, _, cx| {
        page.goes_to_a_found_place(1, cx);
    });
    on_the_page::<GoToTheDefinition>(shell, handle, cx, |page, window, cx| {
        page.leads(Lead::Definition, window, cx);
    });
    on_the_page::<OfferRemedies>(shell, handle, cx, CodePage::asks_for_remedies);
    on_the_page::<OfferWords>(shell, handle, cx, |page, _, cx| {
        page.asks_for_offers_here(cx);
    });
    on_the_page::<RenameSymbol>(shell, handle, cx, |page, window, cx| {
        page.starts_to_rename(window, cx);
    });
    on_the_page::<FormatFile>(shell, handle, cx, |page, window, cx| {
        page.forms(window, cx);
    });
    on_the_page::<FollowTheAgent>(shell, handle, cx, |page, window, cx| {
        page.toggles_following(window, cx);
    });
    on_the_page::<StepBack>(shell, handle, cx, |page, window, cx| {
        page.walks_the_trail(true, window, cx);
    });
    on_the_page::<StepAhead>(shell, handle, cx, |page, window, cx| {
        page.walks_the_trail(false, window, cx);
    });
    on_the_page::<OpenOutside>(shell, handle, cx, |page, window, cx| {
        page.opens_the_front_outside(window, cx);
    });
    on_the_page::<GiveToTheChat>(shell, handle, cx, |page, window, cx| {
        page.gives_to_the_chat(window, cx);
    });
    on_the_page::<FormatOnSave>(shell, handle, cx, |page, window, cx| {
        page.turns_the_form_on_save(window, cx);
    });
    on_the_page::<FindInProject>(shell, handle, cx, |page, window, cx| {
        page.hunts(window, cx);
    });
    on_the_page::<FindTheReferences>(shell, handle, cx, |page, window, cx| {
        page.leads(Lead::References, window, cx);
    });
    on::<SymbolsHere>(shell, handle, cx, |shell, window, cx| {
        asks_by(Sign::Here, shell, window, cx);
    });
    on::<SymbolsOfTheProject>(shell, handle, cx, |shell, window, cx| {
        asks_by(Sign::Symbols, shell, window, cx);
    });
    on_the_page::<ReplaceInFile>(shell, handle, cx, |page, window, cx| {
        page.finds(true, window, cx);
    });
}
