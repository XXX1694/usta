use std::rc::Rc;

use ade_core::ProjectId;
use ade_services::{Known, SentryPlace, signs_in};
use ade_words as say;
use gpui_kit::component::input::InputState;
use gpui_kit::component::v_flex;
use gpui_kit::prelude::*;
use gpui_kit::{App, ClipboardItem, Entity, SharedString, Window};

use super::Tool;
use super::errand::{Errand, run};
use crate::cockpit::Cockpit;
use crate::dialogs::{self, Filling, Question, Weight};
use crate::folio::blank;
use crate::ids;
use crate::page;
use crate::tokens::space;

fn claude(cockpit: &Entity<Cockpit>, cx: &App) -> String {
    let terminals = cockpit.read(cx).terminals().read(cx);
    terminals.claude_program().to_owned()
}

fn shows(
    cockpit: &Entity<Cockpit>,
    errand: Errand,
    keeps: String,
    window: &mut Window,
    cx: &mut App,
) {
    let line = SharedString::from(errand.line.clone());
    let question = Question {
        title: errand.title.clone().into(),
        note: keeps.into(),
        answer: say::connections::run_in_the_terminal(),
        weight: Weight::Usual,
    };
    let (cockpit, copied, errand) = (cockpit.clone(), line.clone(), Rc::new(errand));
    dialogs::tell_with_another_way(
        question,
        line,
        say::connections::copy(),
        window,
        cx,
        move |window, cx| {
            let errand = Errand {
                title: errand.title.clone(),
                line: errand.line.clone(),
                root: errand.root.clone(),
            };
            run(&cockpit, errand, window, cx);
        },
        move |_, cx| {
            cx.write_to_clipboard(ClipboardItem::new_string(copied.to_string()));
        },
    );
}

fn root(cockpit: &Entity<Cockpit>, project: ProjectId, cx: &App) -> Option<std::path::PathBuf> {
    let project = cockpit.read(cx).state().project(project)?;
    Some(project.root.clone())
}

fn adds(
    cockpit: &Entity<Cockpit>,
    project: ProjectId,
    known: Known,
    sentry: Option<&SentryPlace>,
    window: &mut Window,
    cx: &mut App,
) {
    let Some(line) = known.adds(&claude(cockpit, cx), sentry) else {
        return;
    };
    let errand = Errand {
        title: say::connections::connect_title(known.name()),
        line,
        root: root(cockpit, project, cx),
    };
    let keeps = say::connections::claude_keeps_the_sign_in();
    let keeps = match known {
        Known::Jira => [say::connections::jira_is_not_read_only(), keeps].join(" "),
        Known::Linear | Known::Sentry | Known::Figma => keeps.to_owned(),
    };
    shows(cockpit, errand, keeps, window, cx);
}

pub(crate) fn connect(
    cockpit: &Entity<Cockpit>,
    project: ProjectId,
    known: Known,
    window: &mut Window,
    cx: &mut App,
) {
    match known {
        Known::Sentry => asks_for_the_place(cockpit, project, window, cx),
        Known::Linear | Known::Jira | Known::Figma => {
            adds(cockpit, project, known, None, window, cx);
        }
    }
}

pub(crate) fn sign_in(
    cockpit: &Entity<Cockpit>,
    project: ProjectId,
    name: &str,
    window: &mut Window,
    cx: &mut App,
) {
    let errand = Errand {
        title: say::connections::sign_in_title(name),
        line: signs_in(&claude(cockpit, cx), name),
        root: root(cockpit, project, cx),
    };
    let keeps = say::connections::claude_keeps_the_sign_in().to_owned();
    shows(cockpit, errand, keeps, window, cx);
}

pub(super) fn sign_in_to(cockpit: &Entity<Cockpit>, tool: Tool, window: &mut Window, cx: &mut App) {
    let line = match tool {
        Tool::GitHub => "gh auth login",
        Tool::GitLab => "glab auth login",
        Tool::Docker => return,
    };
    let errand = Errand {
        title: say::connections::sign_in_title(tool.name()),
        line: line.to_owned(),
        root: None,
    };
    let keeps = say::connections::the_program_keeps_the_sign_in(tool.program());
    shows(cockpit, errand, keeps, window, cx);
}

fn asks_for_the_place(
    cockpit: &Entity<Cockpit>,
    project: ProjectId,
    window: &mut Window,
    cx: &mut App,
) {
    let mut field = |window: &mut Window| cx.new(|cx| InputState::new(window, cx));
    let (organization, chosen) = (field(window), field(window));
    let shown = (organization.clone(), chosen.clone());
    let body = move |cx: &App| {
        let organization = blank(ids::SENTRY_ORGANIZATION, &shown.0);
        let chosen = blank(ids::SENTRY_PROJECT, &shown.1);
        v_flex()
            .w_full()
            .gap(space::S4)
            .child(organization.named(say::connections::organization()))
            .child(chosen.named(say::connections::project()))
            .child(page::hint(say::connections::this_project_alone(), cx))
    };
    let first = organization.clone();
    let place = move |cx: &App| {
        let (organization, chosen) = (organization.read(cx).value(), chosen.read(cx).value());
        SentryPlace::new(&organization, &chosen)
    };
    let filled = place.clone();
    let filling = Filling {
        title: say::connections::sentry_title(),
        answer: say::connections::next(),
        first,
        is_whole: Rc::new(move |cx| place(cx).is_some()),
    };
    let cockpit = cockpit.clone();
    dialogs::fill(filling, body, window, cx, move |window, cx| {
        if let Some(place) = filled(cx) {
            adds(&cockpit, project, Known::Sentry, Some(&place), window, cx);
        }
    });
}
