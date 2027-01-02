use std::sync::Arc;

use ade_core::{Project, ProjectId};
use ade_words as say;
use gpui_kit::assets::IconName;
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::{ActiveTheme, Sizable as _, Size, StyledExt, h_flex};
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, App, Context, Div, MouseButton, SharedString, TestSupportExt, Window, div,
    transparent_black,
};

use super::Sidebar;
use super::keys::Spot;
use super::lines::Holds;
use super::moves::Plated;
use crate::brands::{command_icon, stack_mark};
use crate::cockpit::GroupKey;
use crate::fault::sign_in_a_list;
use crate::fill;
use crate::shortcuts::AddProject;
use crate::surface::chrome_row;
use crate::tokens::{Type, kit, radius, size, space, toc};
use crate::widgets::{ROW_GROUP, inline_icon};
use crate::words::Words as _;
use crate::{ids, projects};

pub(crate) fn quiet_logo(stack: Option<&str>, cx: &App) -> Div {
    let grey = command_icon(stack)
        .with_size(Size::Size(size::ICON.px()))
        .text_color(fill::idle(cx).opacity(toc::LOGO));
    div()
        .relative()
        .flex_none()
        .size(size::ICON)
        .child(
            div()
                .group_hover(ROW_GROUP, |logo| logo.invisible())
                .child(grey),
        )
        .child(
            div()
                .absolute()
                .inset_0()
                .invisible()
                .group_hover(ROW_GROUP, |logo| logo.visible())
                .child(stack_mark(stack, size::ICON.px(), cx)),
        )
}

fn chevron(open: bool, always: bool, cx: &App) -> Div {
    let sign = inline_icon(match open {
        true => IconName::ChevronDown,
        false => IconName::ChevronRight,
    });
    div()
        .flex_none()
        .text_color(fill::idle(cx))
        .when(!always, |sign| {
            sign.invisible()
                .group_hover(ROW_GROUP, |sign| sign.visible())
        })
        .child(sign)
}

fn folded(project: ProjectId, sessions: usize, cx: &App) -> Option<impl IntoElement + use<>> {
    (sessions > 0).then(|| {
        div()
            .id(ids::sidebar_folded(project))
            .flex_none()
            .tabular()
            .text_color(fill::idle(cx))
            .aria_label(say::count::sessions(sessions))
            .child(SharedString::from(sessions.to_string()))
            .test_support()
    })
}

impl Sidebar {
    pub(super) fn label_row(
        &self,
        key: GroupKey,
        title: &str,
        window: &Window,
        cx: &Context<Self>,
    ) -> AnyElement {
        let spot = Spot::Group(key);
        let title = SharedString::from(title.to_owned());
        let is_folded = self.is_collapsed(key);
        let near = self.walk.is_here(spot) && self.is_walked_by_keys(window, cx);
        let row = caption_row(cx)
            .id(ids::sidebar_group(key))
            .group(ROW_GROUP)
            .rounded(radius::MD)
            .cursor_pointer();
        let row = self
            .walkable(row, spot, title.clone(), cx)
            .aria_expanded(!is_folded)
            .child(title)
            .child(chevron(!is_folded, is_folded || near, cx))
            .test_support()
            .map(|row| self.walk.stop(spot, row));
        under_air(row)
    }

    pub(super) fn projects_label(&self, cx: &Context<Self>) -> AnyElement {
        let adder = self.cockpit.clone();
        let row = caption_row(cx)
            .id(ids::SIDEBAR_PROJECTS)
            .pr(space::ICON_EDGE)
            .child(div().flex_1().child(say::commands::projects()))
            .child(
                Button::new(ids::SIDEBAR_ADD_PROJECT)
                    .ghost()
                    .icon(IconName::Plus)
                    .text_color(cx.theme().muted_foreground)
                    .tooltip_with_action(say::commands::add_project(), &AddProject, None)
                    .on_click(move |_, window, cx| {
                        projects::pick_to_begin(&adder, window, cx);
                    }),
            )
            .test_support();
        under_air(row)
    }

    fn points_at_a_project(
        &mut self,
        project: ProjectId,
        is_over: bool,
        cx: &mut Context<Self>,
    ) {
        let (over, pointed) = match is_over {
            true => (Some(project), Some(project)),
            false => {
                let over = self.over_project.filter(|over| *over != project);
                (over, self.pointed_project)
            }
        };
        if (self.over_project, self.pointed_project) != (over, pointed) {
            (self.over_project, self.pointed_project) = (over, pointed);
            cx.notify();
        }
    }

    fn mark_of(&self, project: &Project, cx: &App) -> AnyElement {
        match self.cockpit.read(cx).fault_of_project(project.id) {
            Some(fault) if fault.waits => sign_in_a_list(ids::GROUND_IN_LIST, &fault, cx),
            _ => quiet_logo(project.stack.as_deref(), cx).into_any_element(),
        }
    }

    fn way_to_earlier(&self, project: ProjectId, count: usize, stop: bool, cx: &App) -> Button {
        let cockpit = self.cockpit.clone();
        Button::new(ids::earlier(project, false))
            .xsmall()
            .label(say::sidebar::count_earlier(count))
            .word(cx.theme().muted_foreground, cx)
            .accessibility_label(say::sidebar::earlier_sessions())
            .tab_stop(stop)
            .on_click(move |_, _, cx| {
                cockpit.update(cx, |cockpit, cx| cockpit.toggle_earlier(project, false, cx));
            })
    }

    pub(super) fn project_line(
        &self,
        project: &Arc<Project>,
        holds: Holds,
        plate: Plated,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let id: ProjectId = project.id;
        let key = GroupKey::Project(id);
        let spot = Spot::Group(key);
        let selected = plate.is_selected();
        let sidebar = cx.entity();
        let pointed = move |is_over: bool, cx: &mut App| {
            sidebar.update(cx, |sidebar, cx| {
                sidebar.points_at_a_project(id, is_over, cx);
            });
        };
        let row = chrome_row(ids::sidebar_project(id), selected, pointed, window, cx);
        let here = self.walk.is_here(spot);
        let near = here && self.is_walked_by_keys(window, cx);
        let is_asked = here || self.pointed_project == Some(id) || window.is_a11y_active();
        let menu = match is_asked {
            true => self.project_menu(id, here, cx).into_any_element(),
            false => room_for_a_menu().into_any_element(),
        };
        let earlier = (holds.live && holds.open && !holds.all && holds.earlier > 0)
            .then(|| self.way_to_earlier(id, holds.earlier, here, cx));
        let takes_room = near || self.over_project == Some(id);
        let ink = match selected {
            true => cx.theme().foreground,
            false => cx.theme().muted_foreground,
        };
        self.walkable(row, spot, project.name.clone().into(), cx)
            .group(ROW_GROUP)
            .when(plate == Plated::Beneath, |row| row.bg(transparent_black()))
            .h(size::ROW_SM)
            .type_meta()
            .text_color(ink)
            .when(selected, |row| row.font_medium())
            .when(holds.anything(), |row| row.aria_expanded(holds.open))
            .pr(space::ICON_EDGE)
            .child(
                h_flex()
                    .id(ids::sidebar_group(key))
                    .flex_1()
                    .min_w_0()
                    .h_full()
                    .gap(space::S2)
                    .child(self.mark_of(project, cx))
                    .child(
                        div()
                            .min_w_0()
                            .truncate()
                            .child(SharedString::from(project.name.clone())),
                    )
                    .when(holds.anything(), |title| {
                        title.children(folded(id, holds.folded, cx)).child(chevron(
                            holds.open,
                            near || !holds.open,
                            cx,
                        ))
                    })
                    .test_support(),
            )
            .child(
                h_flex()
                    .flex_none()
                    .when(!takes_room, |acts| {
                        acts.absolute().right(space::ICON_EDGE)
                    })
                    .when(!near, |acts| {
                        acts.invisible()
                            .group_hover(ROW_GROUP, |acts| acts.visible())
                    })
                    .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                    .children(earlier)
                    .child(menu),
            )
            .test_support()
            .map(|row| self.walk.stop(spot, row))
            .into_any_element()
    }
}

fn room_for_a_menu() -> Div {
    div().flex_none().size(kit::ICON_BUTTON)
}

fn under_air(row: impl IntoElement) -> AnyElement {
    div()
        .w_full()
        .flex_none()
        .pt(toc::OVER_A_CAPTION)
        .child(row)
        .into_any_element()
}

fn caption_row(cx: &Context<Sidebar>) -> Div {
    h_flex()
        .h(size::ROW_SM)
        .px(space::S3)
        .gap(space::S1)
        .type_caption()
        .text_color(fill::idle(cx))
}
