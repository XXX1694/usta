use ade_words as say;
use gpui_kit::component::ActiveTheme;
use gpui_kit::component::button::Button;
use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::component::{h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, Entity, SharedString, TestSupportExt, div};

use super::chronicle::{Chronicle, Page};
use super::words;
use crate::cockpit::Cockpit;
use crate::fault::{Fault, Notice};
use crate::ids;
use crate::tokens::{Type, space};
use crate::words::Words as _;

pub(super) fn instead(page: Option<Page>, chronicle: &Entity<Chronicle>, cx: &App) -> AnyElement {
    let told = match page {
        None => say::commits::no_project_open(),
        Some(Page::Reading) => say::commits::reading_history_dots(),
        Some(Page::Written(_)) => say::commits::no_commits_yet(),
        Some(Page::NoGit) => return without_git(chronicle, cx),
        Some(Page::Failed(fault)) => {
            let cockpit = chronicle.read(cx).cockpit();
            return in_place_of_the_list([ids::COMMITS_EMPTY, ids::COMMITS], *fault, cockpit);
        }
    };
    line(told, cx).into_any_element()
}

pub(crate) fn in_place_of_the_list(
    [id, notice]: [&'static str; 2],
    fault: Fault,
    cockpit: &Entity<Cockpit>,
) -> AnyElement {
    div()
        .id(id)
        .size_full()
        .overflow_y_scroll()
        .px(space::S5)
        .py(space::S3)
        .child(Notice::new(notice, fault, cockpit).yields_when(true))
        .test_support()
        .into_any_element()
}

fn line(told: &'static str, cx: &App) -> impl IntoElement {
    div()
        .id(ids::COMMITS_EMPTY)
        .px(space::S5)
        .py(space::S2)
        .type_meta()
        .text_color(cx.theme().muted_foreground)
        .child(told)
        .test_support()
}

fn without_git(chronicle: &Entity<Chronicle>, cx: &App) -> AnyElement {
    let chronicle = chronicle.clone();
    v_flex()
        .items_start()
        .child(line(say::commits::no_git_in_this(), cx))
        .child(
            div().px(space::S5).child(
                Button::new(ids::COMMITS_SET_UP_GIT)
                    .label(say::commits::set_up_git())
                    .offered(cx.theme().foreground, cx)
                    .on_click(move |_, _, cx| {
                        chronicle.update(cx, |chronicle, cx| chronicle.set_up_git(cx));
                    }),
            ),
        )
        .into_any_element()
}

pub(crate) fn distance(chronicle: &Entity<Chronicle>, cx: &App) -> Option<AnyElement> {
    let apart = chronicle.read(cx).history()?.distance()?;
    let told = words::distance(apart)?;
    let hint = SharedString::from(words::distance_told(apart));
    Some(
        h_flex()
            .id(ids::COMMITS_DISTANCE)
            .flex_none()
            .type_note()
            .text_color(cx.theme().muted_foreground)
            .child(SharedString::from(told))
            .tooltip(move |window, cx| Tooltip::new(hint.clone()).build(window, cx))
            .test_support()
            .into_any_element(),
    )
}
