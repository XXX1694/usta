mod fields;
mod view;

use std::sync::Arc;

use ade_core::{AgentKind, ProjectId};
use gpui_kit::component::WindowExt as _;
use gpui_kit::component::input::{InputEvent, InputState};
use gpui_kit::prelude::*;
use gpui_kit::{App, Context, Entity, FocusHandle, Subscription, Window};

use crate::cockpit::{Availability, CenterView, Choices, Cockpit, SlotStart, Watching, Worktrees};
use crate::fault::Fault;
use crate::readiness::mend;
use crate::readiness::words::Told;
use crate::{demo, dialogs, layout_memory, prefs};

const TITLE: &str = "New session";
const AGENTS: [AgentKind; 3] = [AgentKind::Claude, AgentKind::Codex, AgentKind::Shell];

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Place {
    #[default]
    Folder,
    Worktree,
}

fn usual_place(project: Option<ProjectId>, cx: &App) -> Place {
    let kept = layout_memory::current(cx).in_worktrees;
    match project.is_some_and(|project| kept.contains(&project)) {
        true => Place::Worktree,
        false => Place::Folder,
    }
}

fn remember_the_place(project: ProjectId, place: Place, cx: &mut App) {
    layout_memory::change(cx, |kept| {
        kept.in_worktrees.retain(|known| *known != project);
        if place == Place::Worktree {
            kept.in_worktrees.push(project);
        }
    });
}

pub struct NewSessionForm {
    cockpit: Entity<Cockpit>,
    project: Option<ProjectId>,
    choices: Choices,
    place: Place,
    branch: Entity<InputState>,
    offered_branch: Option<String>,
    setup: bool,
    waiting: bool,
    hurried: bool,
    every_choice: bool,
    mend_focus: FocusHandle,
    start_focus: FocusHandle,
    cancel_focus: FocusHandle,
    _watching: Watching,
    _subscriptions: [Subscription; 2],
}

pub fn open(
    cockpit: &Entity<Cockpit>,
    project: Option<ProjectId>,
    window: &mut Window,
    cx: &mut App,
) {
    if demo::refuses(window, cx) {
        return;
    }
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
    if let Some(first) = opened.read(cx).first_focus(cx) {
        first.focus(window, cx);
    }
}

impl NewSessionForm {
    pub fn new(
        cockpit: Entity<Cockpit>,
        project: Option<ProjectId>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let branch = cx.new(|cx| InputState::new(window, cx));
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
        let watching = cockpit.update(cx, |cockpit, cx| {
            cockpit.look_at_the_ground(cx);
            cockpit.watch_readiness(cx)
        });
        let view = cockpit.read(cx);
        let opened = match view.view() {
            CenterView::Project(project) => Some(project),
            _ => None,
        };
        let project = project
            .or(opened)
            .or_else(|| view.selected_project().map(|project| project.id))
            .or_else(|| view.state().projects().first().map(|project| project.id));
        let mut form = Self {
            cockpit,
            project,
            choices: prefs::current(cx).into(),
            place: usual_place(project, cx),
            branch,
            offered_branch: None,
            setup: false,
            waiting: false,
            hurried: false,
            every_choice: layout_memory::current(cx).every_choice,
            mend_focus: cx.focus_handle(),
            start_focus: cx.focus_handle(),
            cancel_focus: cx.focus_handle(),
            _watching: watching,
            _subscriptions: subscriptions,
        };
        form.learn_worktrees(cx);
        form.name_the_branch(window, cx);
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
        self.place = usual_place(self.project, cx);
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
        } else if self.mend_focus.is_focused(window) {
            self.mend(window, cx);
        } else {
            self.start(window, cx);
        }
    }

    fn first_focus(&self, cx: &App) -> Option<FocusHandle> {
        if self.misses_a_step(cx) || self.fault(cx).is_some_and(|fault| fault.main.is_some()) {
            return Some(self.mend_focus.clone());
        }
        self.can_start(cx).then(|| self.start_focus.clone())
    }

    fn in_the_way(&self, cx: &App) -> Option<Told> {
        (self.choices.agent == AgentKind::Claude)
            .then(|| mend::in_the_way(self.cockpit.read(cx).readiness()))
            .flatten()
    }

    fn misses_a_step(&self, cx: &App) -> bool {
        self.in_the_way(cx).is_some_and(|told| told.step.is_some())
    }

    fn fault(&self, cx: &App) -> Option<Fault> {
        let project = self.project.filter(|_| !self.misses_a_step(cx))?;
        let view = self.cockpit.read(cx);
        let of_the_worktree = || {
            let fault = view.slot_fault(project).cloned();
            fault.filter(|_| self.place(cx) == Place::Worktree)
        };
        view.fault_of_project(project)
            .filter(|_| self.is_held_by_the_project(cx))
            .or_else(of_the_worktree)
    }

    fn is_held_by_the_project(&self, cx: &App) -> bool {
        let view = self.cockpit.read(cx);
        let ground = self.project.and_then(|project| view.ground_of(project));
        ground.is_some_and(|ground| match self.choices.agent {
            AgentKind::Claude => ground.keeps_usta_deaf(),
            AgentKind::Codex | AgentKind::Shell => ground.is_out_of_reach(),
        })
    }

    fn mend(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(step) = self.in_the_way(cx).and_then(|told| told.step) {
            self.cockpit
                .update(cx, |cockpit, cx| cockpit.take_step(step, window, cx));
        } else if let Some(mend) = self.fault(cx).and_then(|fault| fault.main) {
            let cockpit = self.cockpit.clone();
            window.defer(cx, move |window, cx| mend.run(&cockpit, window, cx));
        }
    }

    fn show_every_choice(&mut self, every: bool, cx: &mut Context<Self>) {
        self.every_choice = every;
        layout_memory::change(cx, |kept| kept.every_choice = every);
        cx.notify();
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
        if self.place == Place::Worktree && self.is_looking(cx) {
            self.hurried = true;
            return;
        }
        let place = self.place(cx);
        remember_the_place(project, place, cx);
        if place == Place::Folder {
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
        let held = self.is_held_by_the_project(cx);
        known && !held && !self.agent_missing(cx) && !unnamed && !self.waiting
    }

    fn agent_missing(&self, cx: &App) -> bool {
        self.cockpit.read(cx).availability(self.choices.agent) == Availability::Missing
    }

    fn branch_name(&self, cx: &App) -> String {
        let written = self.branch.read(cx).value().trim().to_owned();
        let free = || self.worktrees(cx)?.free_branch.clone();
        match written.is_empty() {
            true => free().unwrap_or_default(),
            false => written,
        }
    }

    fn name_the_branch(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let free = self
            .worktrees(cx)
            .and_then(|known| known.free_branch.clone());
        if self.offered_branch != free {
            self.offered_branch.clone_from(&free);
            let shown = free.unwrap_or_default();
            self.branch
                .update(cx, |branch, cx| branch.set_placeholder(shown, window, cx));
        }
    }

    fn is_looking(&self, cx: &App) -> bool {
        let view = self.cockpit.read(cx);
        let looks = self
            .project
            .is_some_and(|project| view.is_surveying(project));
        let is_named = !self.branch.read(cx).value().trim().is_empty();
        looks && (self.worktrees(cx).is_none() || !is_named)
    }

    fn worktrees<'a>(&self, cx: &'a App) -> Option<&'a Arc<Worktrees>> {
        self.cockpit.read(cx).worktrees(self.project?)
    }

    fn follow(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.name_the_branch(window, cx);
        if self.hurried && !self.is_looking(cx) {
            self.hurried = false;
            self.start(window, cx);
        }
        let view = self.cockpit.read(cx);
        if self.waiting && !view.preparing_slot() {
            self.waiting = false;
            let failed = self
                .project
                .is_some_and(|project| view.slot_fault(project).is_some());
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
        self.worktrees(cx)
            .is_some_and(|known| known.repository && known.has_commits)
    }

    fn setup_command(&self, cx: &App) -> Option<String> {
        self.cockpit
            .read(cx)
            .project_setup_command(self.project?)
            .map(str::to_owned)
    }
}
