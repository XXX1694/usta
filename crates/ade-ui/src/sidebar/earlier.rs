use ade_core::ProjectId;
use ade_words as say;
use gpui_kit::assets::IconName;
use gpui_kit::component::ActiveTheme;
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, Context, Div, ElementId, SharedString, Stateful, TestSupportExt, Window, div,
};

use super::Sidebar;
use super::keys::Spot;
use super::lines::Quiet;
use crate::surface::chrome_row;
use crate::tokens::{Type, size, space};
use crate::widgets::inline_icon;
use crate::{fill, ids};

impl Sidebar {
    pub(super) fn more_line(
        &self,
        project: ProjectId,
        archived: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let spot = Spot::More(project, archived);
        let line = quiet_line(ids::earlier_more(project, archived), window, cx);
        self.walkable(line, spot, say::sidebar::show_more().into(), cx)
            .child(say::sidebar::show_more())
            .test_support()
            .map(|line| self.walk.stop(spot, line))
            .into_any_element()
    }

    pub(super) fn queue_line(
        &self,
        count: usize,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let told = SharedString::from(say::queue::in_the_queue(count));
        let line = quiet_line(ids::QUEUE_IN_THE_SIDEBAR.into(), window, cx);
        self.walkable(line, Spot::Queue, told.clone(), cx)
            .child(told)
            .child(inline_icon(IconName::ChevronRight).text_color(fill::idle(cx)))
            .test_support()
            .map(|line| self.walk.stop(Spot::Queue, line))
            .into_any_element()
    }

    pub(super) fn quiet_projects(
        &self,
        quiet: Quiet,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let told = SharedString::from(match quiet.are_all {
            true => say::home::projects(quiet.count),
            false => say::sidebar::more_projects(quiet.count),
        });
        let spoken = SharedString::from(say::home::projects(quiet.count));
        let sign = match self.quiet_unfolded {
            true => IconName::ChevronDown,
            false => IconName::ChevronRight,
        };
        let line = quiet_line(ids::QUIET_PROJECTS.into(), window, cx);
        self.walkable(line, Spot::Quiet, spoken, cx)
            .aria_expanded(self.quiet_unfolded)
            .child(told)
            .child(inline_icon(sign).text_color(fill::idle(cx)))
            .test_support()
            .map(|line| self.walk.stop(Spot::Quiet, line))
            .into_any_element()
    }

    pub(super) fn earlier_line(
        &self,
        (project, archived, count): (ProjectId, bool, usize),
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let unfolded = self.cockpit.read(cx).earlier_unfolded(project, archived);
        let chevron = inline_icon(if unfolded {
            IconName::ChevronDown
        } else {
            IconName::ChevronRight
        })
        .text_color(fill::idle(cx));
        let name = match archived {
            true => say::sidebar::archived(),
            false => say::commands::earlier(),
        };
        let spot = Spot::Earlier(project, archived);
        let line = quiet_line(ids::earlier(project, archived), window, cx);
        self.walkable(line, spot, name.into(), cx)
            .aria_expanded(unfolded)
            .child(name)
            .child(chevron)
            .child(div().flex_1())
            .when(!unfolded && count > 0, |line| {
                line.child(SharedString::from(count.to_string()))
            })
            .test_support()
            .map(|line| self.walk.stop(spot, line))
            .into_any_element()
    }
}

fn quiet_line(id: ElementId, window: &mut Window, cx: &mut Context<Sidebar>) -> Stateful<Div> {
    let muted = cx.theme().muted_foreground;
    chrome_row(id, false, |_, _| (), window, cx)
        .h(size::ROW_SM)
        .pl(space::S3 + size::ICON + space::S2)
        .gap(space::S1)
        .type_meta()
        .text_color(muted)
}
