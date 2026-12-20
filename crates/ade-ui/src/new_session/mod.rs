mod fields;

use ade_core::{AgentKind, PermissionMode, Project, ProjectId};
use gpui_kit::component::WindowExt as _;
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::checkbox::Checkbox;
use gpui_kit::component::input::{Input, InputEvent, InputState};
use gpui_kit::component::tab::{Tab, TabBar};
use gpui_kit::component::{ActiveTheme, Disableable, Sizable, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{App, Context, Entity, SharedString, Subscription, TestSupportExt, Window, div};

use self::fields::field;
use crate::cockpit::{Availability, Cockpit, SlotStart};
use crate::ids;
use crate::prefs;
use crate::terminals::agent_program;
use crate::theme::layout;
use crate::tokens::{Type, space};
use crate::widgets::mono;

const AGENTS: [AgentKind; 3] = [AgentKind::Claude, AgentKind::Codex, AgentKind::Shell];

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Place {
    #[default]
    Folder,
    Worktree,
}

pub struct NewSessionForm {
    cockpit: Entity<Cockpit>,
    project: Option<ProjectId>,
    agent: AgentKind,
    mode: PermissionMode,
    place: Place,
    branch: Entity<InputState>,
    setup: bool,
    waiting: bool,
    _subscriptions: [Subscription; 2],
}

pub fn open(
    cockpit: &Entity<Cockpit>,
    project: Option<ProjectId>,
    window: &mut Window,
    cx: &mut App,
) {
    let form = cx.new(|cx| NewSessionForm::new(cockpit.clone(), project, window, cx));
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
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let branch = cx.new(|cx| InputState::new(window, cx).placeholder("fix/login-button"));
        let subscriptions = [
            cx.observe_in(&cockpit, window, |this, _, window, cx| {
                this.follow(window, cx);
            }),
            cx.subscribe(&branch, |_, _, event: &InputEvent, cx| {
                if matches!(event, InputEvent::Change) {
                    cx.notify();
                }
            }),
        ];
        let view = cockpit.read(cx);
        let project = project
            .or_else(|| view.selected_project().map(|project| project.id))
            .or_else(|| view.state().projects().first().map(|project| project.id));
        let form = Self {
            cockpit,
            project,
            agent: AgentKind::Claude,
            mode: prefs::current(cx).default_mode,
            place: Place::default(),
            branch,
            setup: false,
            waiting: false,
            _subscriptions: subscriptions,
        };
        form.learn_worktrees(cx);
        form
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

    pub fn place(&self, cx: &App) -> Place {
        if self.offers_worktree(cx) {
            self.place
        } else {
            Place::Folder
        }
    }

    pub fn set_project(&mut self, project: ProjectId, cx: &mut Context<Self>) {
        self.project = Some(project);
        self.learn_worktrees(cx);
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

    pub fn set_place(&mut self, place: Place, cx: &mut Context<Self>) {
        self.place = place;
        cx.notify();
    }

    pub fn set_branch(&mut self, branch: &str, window: &mut Window, cx: &mut Context<Self>) {
        self.branch.update(cx, |input, cx| {
            input.set_value(branch.to_owned(), window, cx)
        });
        cx.notify();
    }

    pub fn set_setup(&mut self, setup: bool, cx: &mut Context<Self>) {
        self.setup = setup;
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
        if self.place(cx) == Place::Folder {
            window.close_dialog(cx);
            self.cockpit.update(cx, |cockpit, cx| {
                cockpit.start_session(project, agent, mode, window, cx);
            });
            return;
        }
        let branch = self.branch.read(cx).value().trim().to_owned();
        if branch.is_empty() || self.waiting {
            return;
        }
        let setup = self.setup && self.setup_command(cx).is_some();
        let wanted = SlotStart {
            project,
            agent,
            mode,
            branch,
            setup,
        };
        self.waiting = self
            .cockpit
            .update(cx, |cockpit, cx| cockpit.start_in_slot(wanted, window, cx));
        cx.notify();
    }

    fn follow(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let view = self.cockpit.read(cx);
        if self.waiting && !view.preparing_slot() {
            self.waiting = false;
            let failed = self
                .project
                .is_some_and(|project| view.slot_problem(project).is_some());
            if !failed {
                window.close_dialog(cx);
            }
        }
        cx.notify();
    }

    fn learn_worktrees(&self, cx: &mut Context<Self>) {
        if let Some(project) = self.project {
            self.cockpit.update(cx, |cockpit, cx| {
                cockpit.review_worktrees(project, false, cx);
            });
        }
    }

    fn offers_worktree(&self, cx: &App) -> bool {
        self.project.is_some_and(|project| {
            self.cockpit
                .read(cx)
                .worktrees(project)
                .is_some_and(|known| known.repository)
        })
    }

    fn setup_command(&self, cx: &App) -> Option<String> {
        self.cockpit
            .read(cx)
            .project_setup_command(self.project?)
            .map(str::to_owned)
    }

    fn chosen(&self, cx: &App) -> Option<Project> {
        let view = self.cockpit.read(cx);
        self.project
            .and_then(|id| view.state().project(id))
            .map(|project| Project::clone(project))
    }

    fn place_field(&self, place: Place, cx: &Context<Self>) -> impl IntoElement {
        div()
            .id(ids::NEW_SESSION_PLACE)
            .child(
                TabBar::new(ids::NEW_SESSION_PLACE_TABS)
                    .segmented()
                    .small()
                    .selected_index(usize::from(place == Place::Worktree))
                    .on_click(cx.listener(|form, index: &usize, _, cx| {
                        let place = if *index == 1 {
                            Place::Worktree
                        } else {
                            Place::Folder
                        };
                        form.set_place(place, cx);
                    }))
                    .child(Tab::new().label("Project folder"))
                    .child(Tab::new().label("New worktree")),
            )
            .test_support()
    }

    fn note(&self, chosen: Option<&Project>, place: Place, cx: &App) -> Option<String> {
        let view = self.cockpit.read(cx);
        let missing = view.availability(self.agent) == Availability::Missing;
        if let (true, Some(program)) = (missing, agent_program(self.agent)) {
            return Some(format!("{program} was not found in your login shell."));
        }
        let project = chosen?;
        Some(match place {
            Place::Folder => format!("Runs in {}", project.root.display()),
            Place::Worktree => {
                let base = view
                    .worktrees(project.id)
                    .and_then(|known| known.base.clone())
                    .unwrap_or_else(|| "the current branch".to_owned());
                format!("Runs in its own copy of the repository, branched from {base}")
            }
        })
    }
}

impl Render for NewSessionForm {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme();
        let chosen = self.chosen(cx);
        let view = self.cockpit.read(cx);
        let missing = view.availability(self.agent) == Availability::Missing;
        let place = self.place(cx);
        let in_worktree = place == Place::Worktree;
        let problem = self
            .project
            .and_then(|project| view.slot_problem(project))
            .filter(|_| in_worktree)
            .map(str::to_owned);
        let setup = self.setup_command(cx).filter(|_| in_worktree);
        let unnamed = in_worktree && self.branch.read(cx).value().trim().is_empty();
        let note = self.note(chosen.as_ref(), place, cx);
        let ticked = self.setup;
        v_flex()
            .id(ids::NEW_SESSION_FORM)
            .w_full()
            .gap(space::S1)
            .child(field(
                "Project",
                self.project_field(chosen.as_ref(), cx),
                cx,
            ))
            .child(field("Agent", self.agent_field(cx), cx))
            .when(self.agent == AgentKind::Claude, |form| {
                form.child(field("Permissions", self.mode_field(cx), cx))
            })
            .when(self.offers_worktree(cx), |form| {
                form.child(field("Runs in", self.place_field(place, cx), cx))
            })
            .when(in_worktree, |form| {
                form.child(field(
                    "Branch",
                    div()
                        .id(ids::NEW_SESSION_BRANCH)
                        .flex_1()
                        .font_family(theme.mono_font_family.clone())
                        .child(Input::new(&self.branch).small())
                        .test_support(),
                    cx,
                ))
            })
            .children(setup.map(|command| {
                field(
                    "Setup",
                    h_flex()
                        .flex_1()
                        .min_w_0()
                        .gap(space::S2)
                        .child(
                            Checkbox::new(ids::NEW_SESSION_SETUP)
                                .small()
                                .label("Run first")
                                .checked(ticked)
                                .on_click(cx.listener(|form, checked: &bool, _, cx| {
                                    form.set_setup(*checked, cx);
                                })),
                        )
                        .child(
                            mono(SharedString::from(command), cx)
                                .flex_1()
                                .min_w_0()
                                .truncate()
                                .text_color(theme.muted_foreground),
                        ),
                    cx,
                )
            }))
            .children(note.map(|note| {
                div()
                    .pt(space::S2)
                    .w_full()
                    .type_meta()
                    .text_color(theme.muted_foreground)
                    .child(SharedString::from(note))
            }))
            .children(problem.map(|problem| {
                div()
                    .id(ids::NEW_SESSION_PROBLEM)
                    .pt(space::S1)
                    .w_full()
                    .type_meta()
                    .text_color(theme.danger)
                    .child(SharedString::from(problem))
                    .test_support()
            }))
            .child(
                h_flex()
                    .pt(space::S4)
                    .justify_end()
                    .gap(space::S2)
                    .child(
                        Button::new(ids::NEW_SESSION_CANCEL)
                            .ghost()
                            .small()
                            .label("Cancel")
                            .disabled(self.waiting)
                            .on_click(|_, window, cx| window.close_dialog(cx)),
                    )
                    .child(
                        Button::new(ids::NEW_SESSION_START)
                            .primary()
                            .small()
                            .label(if self.waiting {
                                "Preparing…"
                            } else {
                                "Start"
                            })
                            .disabled(chosen.is_none() || missing || unnamed || self.waiting)
                            .on_click(cx.listener(|form, _, window, cx| form.start(window, cx))),
                    ),
            )
            .test_support()
    }
}
