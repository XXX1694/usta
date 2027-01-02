use std::path::Path;

use ade_core::{AgentKind, Effort, ModelChoice, PermissionMode, Project, ProjectId};
use ade_words as say;
use gpui_kit::component::button::Button;
use gpui_kit::component::menu::{DropdownMenu, PopupMenuItem};
use gpui_kit::component::switch::Switch;
use gpui_kit::component::{ActiveTheme, Sizable, h_flex};
use gpui_kit::prelude::*;
use gpui_kit::{App, Context, Div, ElementId, SharedString, TestSupportExt, div};

use super::{AGENTS, NewSessionForm, Place};
use crate::brands::stack_mark;
use crate::choice::{Hang, Options, choice};
use crate::cockpit::{Availability, Choices};
use crate::format::home_path;
use crate::ids;
use crate::projects;
use crate::segmented::{Segment, segmented};

use crate::status::agent_name;
use crate::tokens::{Type, press, size, space, width};
use crate::words::Words as _;

const PLACES: [Place; 2] = [Place::Folder, Place::Worktree];

impl Place {
    fn word(self) -> &'static str {
        match self {
            Self::Folder => say::new_session::project_folder(),
            Self::Worktree => say::new_session::new_worktree(),
        }
    }
}

#[derive(Clone)]
pub(crate) struct Listed {
    pub(crate) id: ProjectId,
    name: SharedString,
    folder: SharedString,
    stack: Option<String>,
}

impl Listed {
    pub(crate) fn of(project: &Project) -> Self {
        let folder = project.root.parent().unwrap_or(Path::new("/"));
        Self {
            id: project.id,
            name: project.name.clone().into(),
            folder: home_path(folder).into(),
            stack: project.stack.clone(),
        }
    }

    pub(crate) fn name(&self, cx: &App) -> Div {
        h_flex()
            .flex_none()
            .gap(space::S2)
            .child(stack_mark(self.stack.as_deref(), size::ICON.px(), cx))
            .child(
                div()
                    .flex_none()
                    .max_w(width::NAME)
                    .truncate()
                    .child(self.name.clone()),
            )
    }

    fn face(&self, cx: &App) -> Div {
        h_flex()
            .flex_1()
            .min_w_0()
            .gap(space::S2)
            .type_meta()
            .child(self.name(cx))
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

    pub(crate) fn item(self) -> PopupMenuItem {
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
        let name = chosen.map_or(say::new_session::choose_a_folder(), |project| {
            project.name.as_str()
        });
        let button = Button::new(ids::NEW_SESSION_PROJECT)
            .word(cx.theme().foreground, cx)
            .ml(-press::PAD)
            .accessibility_label(name.to_owned());
        let button = match chosen {
            Some(project) => button
                .tooltip(home_path(&project.root))
                .child(Listed::of(project).name(cx)),
            None => button.child(say::new_session::choose_a_folder()),
        };
        button.opens(cx).dropdown_menu(move |menu, _, cx| {
            let projects: Vec<Listed> = cockpit
                .read(cx)
                .state()
                .projects()
                .iter()
                .map(|project| Listed::of(project))
                .collect();
            let listed = !projects.is_empty();
            let menu = menu.min_w(width::LANE).max_w(width::LANE);
            let menu =
                projects.into_iter().fold(menu, |menu, project| {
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
                PopupMenuItem::new(say::new_session::add_project()).on_click(
                    move |_, window, cx| {
                        let form = form.clone();
                        projects::pick(&cockpit, window, cx, move |id, _, cx| {
                            form.update(cx, |form, cx| form.set_project(id, cx)).ok();
                        });
                    },
                ),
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
        segmented(
            ids::NEW_SESSION_AGENT,
            AGENTS.map(|agent| {
                let missing = cockpit.availability(agent) == Availability::Missing;
                Segment::new(agent_name(agent))
                    .missing(missing.then(say::new_session::not_installed))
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
            .position(|known| *known == place)
            .unwrap_or_default();
        div()
            .id(ids::NEW_SESSION_PLACE)
            .flex()
            .flex_none()
            .child(segmented(
                ids::NEW_SESSION_PLACE_TABS,
                PLACES.map(|place| Segment::new(place.word())),
                selected,
                move |index: &usize, window, cx| {
                    let Some(place) = PLACES.get(*index).copied() else {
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
            Hang::Start,
            Options::known(
                self.choices.mode,
                &PermissionMode::ALL,
                PermissionMode::label,
            ),
            self.pick(|choices, mode| choices.mode = mode, cx),
            cx,
        )
    }

    pub(super) fn model_field(&self, cx: &Context<Self>) -> impl IntoElement {
        choice(
            ids::NEW_SESSION_MODEL,
            Hang::Start,
            Options::known(self.choices.model, &ModelChoice::ALL, ModelChoice::label),
            self.pick(|choices, model| choices.model = model, cx),
            cx,
        )
    }

    pub(super) fn effort_field(&self, cx: &Context<Self>) -> impl IntoElement {
        choice(
            ids::NEW_SESSION_EFFORT,
            Hang::Start,
            Options::known(self.choices.effort, &Effort::ALL, Effort::label),
            self.pick(|choices, effort| choices.effort = effort, cx),
            cx,
        )
    }

    pub(super) fn orchestrator_field(&self, cx: &Context<Self>) -> impl IntoElement {
        let id = ids::NEW_SESSION_ORCHESTRATOR;
        let switch = Switch::new(ElementId::from((ElementId::from(id), "switch")))
            .accessibility_label(say::settings::orchestrator())
            .checked(self.choices.orchestrates)
            .small()
            .tooltip(say::new_session::hands_out_the_work())
            .on_click(cx.listener(|form, wanted: &bool, _, cx| {
                let wanted = *wanted;
                form.choose(|choices| choices.orchestrates = wanted, cx);
            }));
        h_flex()
            .h(size::ROW_SM)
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
