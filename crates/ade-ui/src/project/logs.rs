use ade_core::ProjectId;
use ade_core::asked::revealed;
use ade_project::LogSource;
use ade_words as say;
use gpui_kit::component::ActiveTheme;
use gpui_kit::component::button::Button;
use gpui_kit::component::v_flex;
use gpui_kit::prelude::*;
use gpui_kit::{Context, Div, SharedString, Stateful, TestSupportExt, div};

use super::ProjectView;
use crate::closed::Part;
use crate::ids;
use crate::page::{self, Leaf};
use crate::panel::services::add;
use crate::sources::Place;
use crate::tokens::{Type, press, space, width};
use crate::widgets::mono;
use crate::words::Words as _;

fn row(project: ProjectId, source: &LogSource, cx: &Context<ProjectView>) -> Stateful<Div> {
    let quiet = cx.theme().muted_foreground;
    let command = SharedString::from(revealed(&source.command).into_owned());
    let known = source.clone();
    let change = Button::new(ids::far_log_change(&source.name))
        .label(say::servers::change())
        .word(cx.theme().foreground, cx)
        .on_click(cx.listener(move |this, _, window, cx| {
            let sources = this.cockpit.read(cx).sources().clone();
            add::ask(&sources, project, Some(&known), window, cx);
        }));
    let place = Place {
        project,
        name: source.name.clone(),
    };
    let remove = Button::new(ids::far_log_remove(&source.name))
        .label(say::servers::remove())
        .word(quiet, cx)
        .mr(-press::PAD)
        .on_click(cx.listener(move |this, _, _, cx| {
            let sources = this.cockpit.read(cx).sources().clone();
            sources.update(cx, |sources, cx| sources.forget(&place, cx));
        }));
    page::entry(ids::far_log(&source.name))
        .gap(space::S3)
        .child(
            div()
                .flex_none()
                .w(width::FIELD)
                .truncate()
                .type_body()
                .child(SharedString::from(source.name.clone())),
        )
        .child(
            mono(command.clone(), cx)
                .id(ids::far_log_command(&source.name))
                .aria_label(command)
                .flex_1()
                .min_w_0()
                .text_color(quiet)
                .test_support(),
        )
        .child(change.flex_none())
        .child(remove.flex_none())
}

pub(super) fn logs(
    view: &ProjectView,
    project: ProjectId,
    leaf: Leaf,
    cx: &Context<ProjectView>,
) -> Option<Div> {
    if !Part::Links.is_open() {
        return None;
    }
    let sources = view.cockpit.read(cx).sources().clone();
    let known = sources.read(cx).of(project);
    let rows: Vec<Stateful<Div>> = known.iter().map(|it| row(project, it, cx)).collect();
    let add = Button::new(ids::ADD_A_LOG)
        .label(say::servers::add_a_log())
        .word(cx.theme().foreground, cx)
        .on_click(move |_, window, cx| add::ask(&sources, project, None, window, cx));
    let title = say::servers::logs_from_servers();
    if rows.is_empty() {
        let only = page::entry(ids::LOGS_NONE).child(add.ml(-press::PAD));
        return Some(page::section(leaf, title, [only], cx));
    }
    let rows = page::section(leaf, title, rows, cx);
    Some(v_flex().w_full().child(rows).child(page::tools(leaf, add)))
}
