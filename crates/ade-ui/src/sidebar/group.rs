use std::sync::Arc;

use ade_core::{Project, ProjectId};
use gpui_kit::assets::IconName;
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::{ActiveTheme, StyledExt, h_flex};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, Context, Div, SharedString, TestSupportExt, Window, div};

use super::Sidebar;
use crate::brands::stack_mark;
use crate::cockpit::GroupKey;
use crate::fill;
use crate::shortcuts::AddProject;
use crate::surface::list_row;
use crate::tokens::{Type, size, space};
use crate::widgets::inline_icon;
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
        caption_row(cx)
            .id(ids::sidebar_group(key))
            .cursor_pointer()
            .on_click(cx.listener(move |this, _, _, cx| this.toggle(key, cx)))
            .child(SharedString::from(title.to_owned()))
            .child(self.chevron(key, cx))
            .test_support()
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
                        projects::pick(&adder, window, cx, |_, _, _| {});
                    }),
            )
            .test_support()
            .into_any_element()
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
        let row = list_row(ids::sidebar_project(id), selected, window, cx);
        let menu = self.project_menu(id, cx);
        row.pr(space::ICON_EDGE)
            .child(
                h_flex()
                    .id(ids::sidebar_group(key))
                    .flex_1()
                    .min_w_0()
                    .h_full()
                    .gap(space::S2)
                    .on_click(cx.listener(move |this, _, _, cx| {
                        if empty {
                            this.cockpit
                                .update(cx, |cockpit, cx| cockpit.open_project(id, cx));
                        } else {
                            this.toggle(key, cx);
                        }
                    }))
                    .child(stack_mark(project.stack.as_deref(), size::ICON, cx))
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
            .child(menu)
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
