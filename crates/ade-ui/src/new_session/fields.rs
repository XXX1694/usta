use std::path::Path;

use ade_core::{AgentKind, Effort, ModelChoice, PermissionMode, Project, ProjectId};
use gpui_kit::component::button::Button;
use gpui_kit::component::menu::{DropdownMenu, PopupMenuItem};
use gpui_kit::component::switch::Switch;
use gpui_kit::component::{ActiveTheme, Sizable, h_flex};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, Context, Div, ElementId, SharedString, TestSupportExt, div};

use super::{AGENTS, NewSessionForm, Place};
use crate::brands::stack_mark;
use crate::choice::{Fit, choice};
use crate::cockpit::{Availability, Choices};
use crate::format::home_path;
use crate::ids;
use crate::projects;
use crate::segmented::{Segment, segmented_lane};
use crate::status::agent_name;
use crate::tokens::{Type, size, space, width};

const ORCHESTRATES: &str = "Plans and delegates; subagents write the code";
const NOT_INSTALLED: &str = "not installed";
const NO_PROJECT: &str = "Choose a folder";
const PLACES: [(&str, Place); 2] = [
    ("Project folder", Place::Folder),
    ("New worktree", Place::Worktree),
];

#[derive(Clone)]
struct Listed {
    id: ProjectId,
    name: SharedString,
    folder: SharedString,
    stack: Option<String>,
}

impl Listed {
    fn of(project: &Project) -> Self {
        let folder = project.root.parent().unwrap_or(Path::new("/"));
        Self {
            id: project.id,
            name: project.name.clone().into(),
            folder: home_path(folder).into(),
            stack: project.stack.clone(),
        }
    }

    fn face(&self, cx: &App) -> Div {
        h_flex()
            .flex_1()
            .min_w_0()
            .gap(space::S2)
            .type_meta()
            .child(stack_mark(self.stack.as_deref(), size::ICON, cx))
            .child(div().min_w_0().truncate().child(self.name.clone()))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .truncate()
                    .type_caption()
                    .text_color(cx.theme().muted_foreground)
                    .child(self.folder.clone()),
            )
    }

    fn item(self) -> PopupMenuItem {
        let name = self.name.clone();
        PopupMenuItem::element(move |_, cx| self.face(cx)).accessibility_label(name)
    }
}

impl NewSessionForm {
    pub(super) fn project_field(
        &self,
        chosen: Option<&Project>,
        cx: &Context<Self>,
    ) -> impl IntoElement {
        let cockpit = self.cockpit.clone();
        let form = cx.weak_entity();
        let current = self.project;
        let name = chosen.map_or(NO_PROJECT, |project| project.name.as_str());
        let face = match chosen {
            Some(project) => Listed::of(project).face(cx),
            None => div().type_meta().child(NO_PROJECT),
        };
        Button::new(ids::NEW_SESSION_PROJECT)
            .outline()
            .w_full()
            .accessibility_label(name.to_owned())
            .child(face)
            .dropdown_caret(true)
            .dropdown_menu(move |menu, _, cx| {
                let projects: Vec<Listed> = cockpit
                    .read(cx)
                    .state()
                    .projects()
                    .iter()
                    .map(|project| Listed::of(project))
                    .collect();
                let listed = !projects.is_empty();
                let menu = menu.min_w(width::LANE).max_w(width::LANE);
                let menu = projects.into_iter().fold(menu, |menu, project| {
                    let (form, id) = (form.clone(), project.id);
                    menu.item(project.item().checked(current == Some(id)).on_click(
                        move |_, _, cx| {
                            form.update(cx, |form, cx| form.set_project(id, cx)).ok();
                        },
                    ))
                });
                let menu = if listed { menu.separator() } else { menu };
                let (cockpit, form) = (cockpit.clone(), form.clone());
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
        let start = self.start_focus.clone();
        let cockpit = self.cockpit.read(cx);
        let selected = AGENTS
            .iter()
            .position(|agent| *agent == self.choices.agent)
            .unwrap_or_default();
        segmented_lane(
            ids::NEW_SESSION_AGENT,
            AGENTS.map(|agent| {
                let missing = cockpit.availability(agent) == Availability::Missing;
                Segment::new(agent_name(agent)).missing(missing.then_some(NOT_INSTALLED))
            }),
            selected,
            move |index: &usize, window, cx| {
                let agent = AGENTS.get(*index).copied().unwrap_or(AgentKind::Claude);
                form.update(cx, |form, cx| {
                    form.choose(|choices| choices.agent = agent, cx);
                })
                .ok();
                if !window.last_input_was_keyboard() {
                    start.focus(window, cx);
                }
            },
            cx,
        )
    }

    pub(super) fn place_field(&self, place: Place, cx: &Context<Self>) -> impl IntoElement {
        let form = cx.weak_entity();
        let selected = PLACES
            .iter()
            .position(|(_, known)| *known == place)
            .unwrap_or_default();
        div()
            .id(ids::NEW_SESSION_PLACE)
            .w_full()
            .child(segmented_lane(
                ids::NEW_SESSION_PLACE_TABS,
                PLACES.map(|(label, _)| Segment::new(label)),
                selected,
                move |index: &usize, window, cx| {
                    let Some((_, place)) = PLACES.get(*index).copied() else {
                        return;
                    };
                    form.update(cx, |form, cx| {
                        form.set_place(place, cx);
                        form.focus_after_place(place, window, cx);
                    })
                    .ok();
                },
                cx,
            ))
            .test_support()
    }

    pub(super) fn mode_field(&self, cx: &Context<Self>) -> impl IntoElement {
        choice(
            ids::NEW_SESSION_MODE,
            Fit::Lane,
            self.choices.mode,
            &PermissionMode::ALL,
            PermissionMode::label,
            self.pick(|choices, mode| choices.mode = mode, cx),
        )
    }

    pub(super) fn thinking_field(&self, cx: &Context<Self>) -> impl IntoElement {
        let half = |control: AnyElement| div().flex_1().min_w_0().child(control);
        let model = choice(
            ids::NEW_SESSION_MODEL,
            Fit::Lane,
            self.choices.model,
            &ModelChoice::ALL,
            ModelChoice::label,
            self.pick(|choices, model| choices.model = model, cx),
        );
        let effort = choice(
            ids::NEW_SESSION_EFFORT,
            Fit::Lane,
            self.choices.effort,
            &Effort::ALL,
            Effort::label,
            self.pick(|choices, effort| choices.effort = effort, cx),
        );
        h_flex()
            .w_full()
            .gap(space::S3)
            .child(half(model.into_any_element()))
            .child(
                div()
                    .flex_none()
                    .text_color(cx.theme().muted_foreground)
                    .child("Effort"),
            )
            .child(half(effort.into_any_element()))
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
            .w_full()
            .gap(space::S3)
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .type_meta()
                    .text_color(cx.theme().muted_foreground)
                    .child(ORCHESTRATES),
            )
            .child(div().id(id).flex_none().child(switch).test_support())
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
        .w_full()
        .min_h(size::ROW_SM)
        .gap(space::S3)
        .child(
            div()
                .w(width::LABEL)
                .flex_none()
                .text_color(cx.theme().muted_foreground)
                .child(label),
        )
        .child(div().flex_1().min_w_0().child(control))
}
