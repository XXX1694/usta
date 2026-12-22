use ade_core::{Effort, ModelChoice, PermissionMode, Project, ProjectId};
use gpui_kit::component::button::Button;
use gpui_kit::component::menu::{DropdownMenu, PopupMenuItem};
use gpui_kit::component::switch::Switch;
use gpui_kit::component::{ActiveTheme, Sizable, h_flex};
use gpui_kit::prelude::*;
use gpui_kit::{App, Context, Div, ElementId, TestSupportExt, div};

use super::{AGENTS, NewSessionForm};
use crate::choice::choice;
use crate::cockpit::{Availability, Choices};
use crate::ids;
use crate::projects;
use crate::status::agent_name;
use crate::tokens::{Type, size, space, width};

const ORCHESTRATES: &str = "Plans and delegates; subagents write the code";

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
        let current = self.choices.agent;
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
                                form.update(cx, |form, cx| {
                                    form.choose(|choices| choices.agent = agent, cx);
                                })
                                .ok();
                            }),
                    )
                })
            })
    }

    pub(super) fn mode_field(&self, cx: &Context<Self>) -> impl IntoElement {
        choice(
            ids::NEW_SESSION_MODE,
            self.choices.mode,
            &PermissionMode::ALL,
            PermissionMode::label,
            self.pick(|choices, mode| choices.mode = mode, cx),
        )
    }

    pub(super) fn model_field(&self, cx: &Context<Self>) -> impl IntoElement {
        choice(
            ids::NEW_SESSION_MODEL,
            self.choices.model,
            &ModelChoice::ALL,
            ModelChoice::label,
            self.pick(|choices, model| choices.model = model, cx),
        )
    }

    pub(super) fn effort_field(&self, cx: &Context<Self>) -> impl IntoElement {
        choice(
            ids::NEW_SESSION_EFFORT,
            self.choices.effort,
            &Effort::ALL,
            Effort::label,
            self.pick(|choices, effort| choices.effort = effort, cx),
        )
    }

    pub(super) fn orchestrator_field(&self, cx: &Context<Self>) -> impl IntoElement {
        let id = ids::NEW_SESSION_ORCHESTRATOR;
        let switch = Switch::new(ElementId::from((ElementId::from(id), "switch")))
            .checked(self.choices.orchestrates)
            .small()
            .on_click(cx.listener(|form, wanted: &bool, _, cx| {
                let wanted = *wanted;
                form.choose(|choices| choices.orchestrates = wanted, cx);
            }));
        h_flex()
            .flex_1()
            .min_w_0()
            .gap(space::S2)
            .child(div().id(id).flex_none().child(switch).test_support())
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .type_meta()
                    .text_color(cx.theme().muted_foreground)
                    .child(ORCHESTRATES),
            )
    }

    fn pick<T: 'static>(
        &self,
        set: fn(&mut Choices, T),
        cx: &Context<Self>,
    ) -> impl Fn(T, &mut App) + 'static {
        let form = cx.weak_entity();
        move |wanted, cx| {
            form.update(cx, |form, cx| {
                form.choose(|choices| set(choices, wanted), cx);
            })
            .ok();
        }
    }
}

pub(super) fn field(label: &'static str, control: impl IntoElement, cx: &App) -> Div {
    h_flex()
        .h(size::ROW_LG)
        .gap(space::S3)
        .child(
            div()
                .w(width::FORM_LABEL)
                .flex_none()
                .text_color(cx.theme().muted_foreground)
                .child(label),
        )
        .child(control)
}
