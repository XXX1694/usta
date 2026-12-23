use std::sync::Arc;

use ade_core::{Project, ProjectId};
use gpui_kit::assets::IconName;
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::{ActiveTheme, StyledExt, h_flex};
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, App, Context, Div, MouseButton, SharedString, TestSupportExt, Window, div,
};

use super::Sidebar;
use super::keys::Spot;
use crate::brands::stack_mark;
use crate::cockpit::GroupKey;
use crate::fault::sign_in_a_list;
use crate::fill;
use crate::shortcuts::AddProject;
use crate::surface::list_row;
use crate::tokens::{Type, radius, size, space, toc};
use crate::widgets::{ROW_GROUP, inline_icon};
use crate::{ids, projects};

const PROJECTS: &str = "Projects";
const ADD_PROJECT: &str = "Add project";

impl Sidebar {
    fn chevron(&self, key: GroupKey, cx: &Context<Self>) -> impl IntoElement {
        inline_icon(if self.is_collapsed(key) {
            IconName::ChevronRight
        } else {
            IconName::ChevronDown
        })
        .text_color(fill::idle(cx))
    }

    pub(super) fn label_row(&self, key: GroupKey, title: &str, cx: &Context<Self>) -> AnyElement {
        let spot = Spot::Group(key);
        let title = SharedString::from(title.to_owned());
        let row = caption_row(cx)
            .id(ids::sidebar_group(key))
            .rounded(radius::MD)
            .cursor_pointer();
        self.walkable(row, spot, title.clone(), cx)
            .aria_expanded(!self.is_collapsed(key))
            .child(title)
            .child(self.chevron(key, cx))
            .test_support()
            .map(|row| self.walk.stop(spot, row))
            .into_any_element()
    }

    pub(super) fn projects_label(&self, cx: &Context<Self>) -> AnyElement {
        let adder = self.cockpit.clone();
        caption_row(cx)
            .id(ids::SIDEBAR_PROJECTS)
            .pr(space::ICON_EDGE)
            .child(div().flex_1().child(PROJECTS))
            .child(
                Button::new(ids::SIDEBAR_ADD_PROJECT)
                    .ghost()
                    .icon(IconName::Plus)
                    .text_color(cx.theme().muted_foreground)
                    .tooltip_with_action(ADD_PROJECT, &AddProject, None)
                    .on_click(move |_, window, cx| {
                        projects::pick_to_begin(&adder, window, cx);
                    }),
            )
            .test_support()
            .into_any_element()
    }

    fn mark_of(&self, project: &Project, cx: &App) -> AnyElement {
        match self.cockpit.read(cx).fault_of_project(project.id) {
            Some(fault) if fault.waits => sign_in_a_list(ids::GROUND_IN_LIST, &fault, cx),
            _ => div()
                .opacity(toc::LOGO)
                .child(stack_mark(project.stack.as_deref(), size::ICON, cx))
                .into_any_element(),
        }
    }

    pub(super) fn project_header(
        &self,
        project: &Arc<Project>,
        empty: bool,
        selected: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let id: ProjectId = project.id;
        let key = GroupKey::Project(id);
        let spot = Spot::Group(key);
        let row = list_row(ids::sidebar_project(id), selected, window, cx);
        let menu = self.project_menu(id, self.walk.is_here(spot), cx);
        let near = self.walk.is_here(spot) && self.walk.holds(window, cx);
        self.walkable(row, spot, project.name.clone().into(), cx)
            .group(ROW_GROUP)
            .type_meta()
            .text_color(if selected {
                cx.theme().foreground
            } else {
                cx.theme().muted_foreground
            })
            .when(selected, |row| row.font_semibold())
            .when(!empty, |row| row.aria_expanded(!self.is_collapsed(key)))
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
                    .when(!empty, |title| {
                        title.child(div().flex_none().child(self.chevron(key, cx)))
                    })
                    .test_support(),
            )
            .child(
                div()
                    .flex_none()
                    .when(!near, |more| {
                        more.invisible()
                            .group_hover(ROW_GROUP, |more| more.visible())
                    })
                    .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                    .child(menu),
            )
            .test_support()
            .map(|row| self.walk.stop(spot, row))
            .into_any_element()
    }
}

fn caption_row(cx: &Context<Sidebar>) -> Div {
    h_flex()
        .h(size::ROW_SM)
        .px(space::S3)
        .gap(space::S1)
        .type_caption()
        .font_medium()
        .text_color(cx.theme().muted_foreground)
}
