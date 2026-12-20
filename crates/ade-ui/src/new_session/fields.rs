use ade_core::{PermissionMode, Project, ProjectId};
use gpui_kit::component::button::Button;
use gpui_kit::component::menu::{DropdownMenu, PopupMenuItem};
use gpui_kit::component::{ActiveTheme, h_flex};
use gpui_kit::prelude::*;
use gpui_kit::{App, Context, Div, div};

use super::{AGENTS, NewSessionForm};
use crate::cockpit::Availability;
use crate::ids;
use crate::projects;
use crate::status::agent_name;
use crate::tokens::{size, space, width};

impl NewSessionForm {
    pub(super) fn project_field(
        &self,
        chosen: Option<&Project>,
        cx: &Context<Self>,
    ) -> impl IntoElement {
        let cockpit = self.cockpit.clone();
        let form = cx.weak_entity();
        let current = self.project;
        let label = chosen.map_or_else(
            || "Choose a folder".to_owned(),
            |project| project.name.clone(),
        );
        Button::new(ids::NEW_SESSION_PROJECT)
            .outline()
            .label(label)
            .dropdown_caret(true)
            .flex_shrink_1()
            .min_w_0()
            .max_w(width::NOTE)
            .dropdown_menu(move |menu, _, cx| {
                let projects: Vec<(ProjectId, String)> = cockpit
                    .read(cx)
                    .state()
                    .projects()
                    .iter()
                    .map(|project| (project.id, project.name.clone()))
                    .collect();
                let listed = !projects.is_empty();
                let menu = projects.into_iter().fold(menu, |menu, (id, name)| {
                    let form = form.clone();
                    menu.item(
                        PopupMenuItem::new(name)
                            .checked(current == Some(id))
                            .on_click(move |_, _, cx| {
                                form.update(cx, |form, cx| form.set_project(id, cx)).ok();
                            }),
                    )
                });
                let menu = if listed { menu.separator() } else { menu };
                let cockpit = cockpit.clone();
                let form = form.clone();
                menu.item(
                    PopupMenuItem::new("Add project…").on_click(move |_, window, cx| {
                        let form = form.clone();
                        projects::pick(&cockpit, window, cx, move |id, _, cx| {
                            form.update(cx, |form, cx| form.set_project(id, cx)).ok();
                        });
                    }),
                )
            })
    }

    pub(super) fn agent_field(&self, cx: &Context<Self>) -> impl IntoElement {
        let form = cx.weak_entity();
        let current = self.agent;
        let cockpit = self.cockpit.clone();
        Button::new(ids::NEW_SESSION_AGENT)
            .outline()
            .label(agent_name(current))
            .dropdown_caret(true)
            .dropdown_menu(move |menu, _, cx| {
                AGENTS.into_iter().fold(menu, |menu, agent| {
                    let form = form.clone();
                    let missing = cockpit.read(cx).availability(agent) == Availability::Missing;
                    let label = if missing {
                        format!("{} (not installed)", agent_name(agent))
                    } else {
                        agent_name(agent).to_owned()
                    };
                    menu.item(
                        PopupMenuItem::new(label)
                            .checked(agent == current)
                            .disabled(missing)
                            .on_click(move |_, _, cx| {
                                form.update(cx, |form, cx| form.set_agent(agent, cx)).ok();
                            }),
                    )
                })
            })
    }

    pub(super) fn mode_field(&self, cx: &Context<Self>) -> impl IntoElement {
        let form = cx.weak_entity();
        let current = self.mode;
        Button::new(ids::NEW_SESSION_MODE)
            .outline()
            .label(current.label())
            .dropdown_caret(true)
            .dropdown_menu(move |menu, _, _| {
                PermissionMode::ALL.into_iter().fold(menu, |menu, mode| {
                    let form = form.clone();
                    menu.item(
                        PopupMenuItem::new(mode.label())
                            .checked(mode == current)
                            .on_click(move |_, _, cx| {
                                form.update(cx, |form, cx| form.set_mode(mode, cx)).ok();
                            }),
                    )
                })
            })
    }
}

pub(super) fn field(label: &'static str, control: impl IntoElement, cx: &App) -> Div {
    h_flex()
        .h(size::ROW_LG)
        .gap(space::S3)
        .child(
            div()
                .w(width::LABEL)
                .flex_none()
                .text_color(cx.theme().muted_foreground)
                .child(label),
        )
        .child(control)
}
