use ade_core::{AgentKind, PermissionMode, Project, ProjectId};
use gpui_kit::component::WindowExt as _;
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::menu::{DropdownMenu, PopupMenuItem};
use gpui_kit::component::{ActiveTheme, Disableable, Sizable, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{
    App, Context, Div, Entity, SharedString, Subscription, TestSupportExt, Window, div,
};

use crate::cockpit::{Availability, Cockpit};
use crate::ids;
use crate::projects;
use crate::status::agent_name;
use crate::terminals::agent_program;
use crate::theme::layout;
use crate::widgets::mono;

const AGENTS: [AgentKind; 3] = [AgentKind::Claude, AgentKind::Codex, AgentKind::Shell];

pub struct NewSessionForm {
    cockpit: Entity<Cockpit>,
    project: Option<ProjectId>,
    agent: AgentKind,
    mode: PermissionMode,
    _observer: Subscription,
}

pub fn open(
    cockpit: &Entity<Cockpit>,
    project: Option<ProjectId>,
    window: &mut Window,
    cx: &mut App,
) {
    let form = cx.new(|cx| NewSessionForm::new(cockpit.clone(), project, cx));
    window.open_dialog(cx, move |dialog, _, _| {
        dialog
            .title("New session")
            .w(layout::DIALOG_WIDTH)
            .child(form.clone())
    });
}

impl NewSessionForm {
    pub fn new(
        cockpit: Entity<Cockpit>,
        project: Option<ProjectId>,
        cx: &mut Context<Self>,
    ) -> Self {
        let observer = cx.observe(&cockpit, |_, _, cx| cx.notify());
        let view = cockpit.read(cx);
        let project = project
            .or_else(|| view.selected_project().map(|project| project.id))
            .or_else(|| view.state().projects().first().map(|project| project.id));
        Self {
            cockpit,
            project,
            agent: AgentKind::Claude,
            mode: PermissionMode::Default,
            _observer: observer,
        }
    }

    pub fn project(&self) -> Option<ProjectId> {
        self.project
    }

    pub fn agent(&self) -> AgentKind {
        self.agent
    }

    pub fn mode(&self) -> PermissionMode {
        self.mode
    }

    pub fn set_project(&mut self, project: ProjectId, cx: &mut Context<Self>) {
        self.project = Some(project);
        cx.notify();
    }

    pub fn set_agent(&mut self, agent: AgentKind, cx: &mut Context<Self>) {
        self.agent = agent;
        cx.notify();
    }

    pub fn set_mode(&mut self, mode: PermissionMode, cx: &mut Context<Self>) {
        self.mode = mode;
        cx.notify();
    }

    pub fn start(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(project) = self.project else {
            return;
        };
        let agent = self.agent;
        let mode = match agent {
            AgentKind::Claude => self.mode,
            AgentKind::Codex | AgentKind::Shell => PermissionMode::Default,
        };
        window.close_dialog(cx);
        self.cockpit.update(cx, |cockpit, cx| {
            cockpit.start_session(project, agent, mode, window, cx);
        });
    }

    fn chosen(&self, cx: &App) -> Option<Project> {
        let view = self.cockpit.read(cx);
        self.project
            .and_then(|id| view.state().project(id))
            .map(|project| Project::clone(project))
    }

    fn project_field(&self, chosen: Option<&Project>, cx: &Context<Self>) -> impl IntoElement {
        let cockpit = self.cockpit.clone();
        let form = cx.weak_entity();
        let current = self.project;
        let label = chosen.map_or_else(
            || "Choose a folder".to_owned(),
            |project| project.name.clone(),
        );
        Button::new(ids::NEW_SESSION_PROJECT)
            .outline()
            .small()
            .label(label)
            .dropdown_caret(true)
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

    fn agent_field(&self, cx: &Context<Self>) -> impl IntoElement {
        let form = cx.weak_entity();
        let current = self.agent;
        let cockpit = self.cockpit.clone();
        Button::new(ids::NEW_SESSION_AGENT)
            .outline()
            .small()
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

    fn mode_field(&self, cx: &Context<Self>) -> impl IntoElement {
        let form = cx.weak_entity();
        let current = self.mode;
        Button::new(ids::NEW_SESSION_MODE)
            .outline()
            .small()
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

fn field(label: &'static str, control: impl IntoElement, cx: &App) -> Div {
    h_flex()
        .h_8()
        .gap_3()
        .child(
            div()
                .w_24()
                .flex_none()
                .text_color(cx.theme().muted_foreground)
                .child(label),
        )
        .child(control)
}

impl Render for NewSessionForm {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme();
        let chosen = self.chosen(cx);
        let missing = self.cockpit.read(cx).availability(self.agent) == Availability::Missing;
        let note = match (&chosen, missing, agent_program(self.agent)) {
            (_, true, Some(program)) => {
                Some(format!("{program} was not found in your login shell."))
            }
            (Some(project), _, _) => Some(format!("Runs in {}", project.root.display())),
            (None, _, _) => None,
        };
        v_flex()
            .id(ids::NEW_SESSION_FORM)
            .w_full()
            .gap_1()
            .child(field(
                "Project",
                self.project_field(chosen.as_ref(), cx),
                cx,
            ))
            .child(field("Agent", self.agent_field(cx), cx))
            .when(self.agent == AgentKind::Claude, |form| {
                form.child(field("Permissions", self.mode_field(cx), cx))
            })
            .children(note.map(|note| {
                mono(SharedString::from(note), cx)
                    .pt_2()
                    .w_full()
                    .truncate()
                    .text_color(theme.muted_foreground)
            }))
            .child(
                h_flex()
                    .pt_4()
                    .justify_end()
                    .gap_2()
                    .child(
                        Button::new(ids::NEW_SESSION_CANCEL)
                            .ghost()
                            .small()
                            .label("Cancel")
                            .on_click(|_, window, cx| window.close_dialog(cx)),
                    )
                    .child(
                        Button::new(ids::NEW_SESSION_START)
                            .primary()
                            .small()
                            .label("Start")
                            .disabled(chosen.is_none() || missing)
                            .on_click(cx.listener(|form, _, window, cx| form.start(window, cx))),
                    ),
            )
            .test_support()
    }
}
