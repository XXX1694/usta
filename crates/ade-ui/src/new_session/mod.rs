mod fields;
mod view;

use ade_core::{AgentKind, ProjectId};
use gpui_kit::component::WindowExt as _;
use gpui_kit::component::input::{InputEvent, InputState};
use gpui_kit::prelude::*;
use gpui_kit::{App, Context, Entity, FocusHandle, Subscription, Window};

use crate::cockpit::{Availability, CenterView, Choices, Cockpit, SlotStart};
use crate::{dialogs, prefs};

const TITLE: &str = "New session";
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
    choices: Choices,
    place: Place,
    branch: Entity<InputState>,
    setup: bool,
    waiting: bool,
    start_focus: FocusHandle,
    cancel_focus: FocusHandle,
    _subscriptions: [Subscription; 2],
}

pub fn open(
    cockpit: &Entity<Cockpit>,
    project: Option<ProjectId>,
    window: &mut Window,
    cx: &mut App,
) {
    let form = cx.new(|cx| NewSessionForm::new(cockpit.clone(), project, window, cx));
    let opened = form.clone();
    window.open_dialog(cx, move |dialog, _, cx| {
        let (confirmed, dismissed) = (form.clone(), form.clone());
        dialogs::form(dialog, TITLE, cx)
            .on_ok(move |_, window, cx| {
                confirmed.update(cx, |form, cx| form.confirm(window, cx));
                false
            })
            .on_cancel(move |_, _, cx| !dismissed.read(cx).waiting)
            .child(form.clone())
    });
    if opened.read(cx).can_start(cx) {
        opened.read(cx).start_focus.clone().focus(window, cx);
    }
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
        let opened = match view.view() {
            CenterView::Project(project) => Some(project),
            _ => None,
        };
        let project = project
            .or(opened)
            .or_else(|| view.selected_project().map(|project| project.id))
            .or_else(|| view.state().projects().first().map(|project| project.id));
        let form = Self {
            cockpit,
            project,
            choices: prefs::current(cx).into(),
            place: Place::default(),
            branch,
            setup: false,
            waiting: false,
            start_focus: cx.focus_handle(),
            cancel_focus: cx.focus_handle(),
            _subscriptions: subscriptions,
        };
        form.learn_worktrees(cx);
        form
    }

    pub fn project(&self) -> Option<ProjectId> {
        self.project
    }

    pub fn choices(&self) -> Choices {
        self.choices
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

    pub fn choose(&mut self, change: impl FnOnce(&mut Choices), cx: &mut Context<Self>) {
        change(&mut self.choices);
        cx.notify();
    }

    pub fn set_place(&mut self, place: Place, cx: &mut Context<Self>) {
        self.place = place;
        cx.notify();
    }

    fn focus_after_place(&self, place: Place, window: &mut Window, cx: &mut Context<Self>) {
        match place {
            Place::Worktree => self
                .branch
                .update(cx, |branch, cx| branch.focus(window, cx)),
            Place::Folder if window.last_input_was_keyboard() => {}
            Place::Folder => self.start_focus.focus(window, cx),
        }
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

    fn confirm(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.cancel_focus.is_focused(window) {
            self.cancel(window, cx);
        } else {
            self.start(window, cx);
        }
    }

    fn cancel(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !self.waiting {
            window.close_dialog(cx);
        }
    }

    pub fn start(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(project) = self.project.filter(|_| self.can_start(cx)) else {
            return;
        };
        let choices = self.choices;
        if self.place(cx) == Place::Folder {
            window.close_dialog(cx);
            self.cockpit.update(cx, |cockpit, cx| {
                cockpit.start_session(project, choices, window, cx);
            });
            return;
        }
        let wanted = SlotStart {
            project,
            choices,
            branch: self.branch_name(cx),
            setup: self.setup && self.setup_command(cx).is_some(),
        };
        self.waiting = self
            .cockpit
            .update(cx, |cockpit, cx| cockpit.start_in_slot(wanted, window, cx));
        cx.notify();
    }

    fn can_start(&self, cx: &App) -> bool {
        let view = self.cockpit.read(cx);
        let known = self
            .project
            .is_some_and(|project| view.state().project(project).is_some());
        let unnamed = self.place(cx) == Place::Worktree && self.branch_name(cx).is_empty();
        known && !self.agent_missing(cx) && !unnamed && !self.waiting
    }

    fn agent_missing(&self, cx: &App) -> bool {
        self.cockpit.read(cx).availability(self.choices.agent) == Availability::Missing
    }

    fn branch_name(&self, cx: &App) -> String {
        self.branch.read(cx).value().trim().to_owned()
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
}
