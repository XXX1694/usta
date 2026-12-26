mod fields;
mod issue;
mod issue_view;
mod picks;
mod picks_view;
mod place;
mod several;
mod several_view;
mod start;
mod task_link;
mod view;

use ade_core::{AgentKind, ProjectId};
use ade_git::CommitId;
use ade_services::TaskLink;
use ade_words as say;
use gpui_kit::component::WindowExt as _;
use gpui_kit::component::input::{InputEvent, InputState, TextareaState};
use gpui_kit::prelude::*;
use gpui_kit::{App, Context, Entity, FocusHandle, Focusable as _, Global, Subscription, Window};

use self::issue::Sighted;
use self::picks::Picks;
use self::place::usual_place;
use self::several::Several;
use self::start::Coming;
use crate::cockpit::{CenterView, Choices, Cockpit, TakenIssue, Watching};
use crate::fault::Fault;
use crate::readiness::mend;
use crate::readiness::words::Told;
use crate::{demo, dialogs, layout_memory, prefs};

const TASK_LINES: usize = 6;
const AGENTS: [AgentKind; 3] = [AgentKind::Claude, AgentKind::Codex, AgentKind::Shell];

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Place {
    #[default]
    Folder,
    Worktree,
}

#[derive(Default)]
struct Written {
    words: String,
    issue: Option<TakenIssue>,
}

impl Global for Written {}

pub struct NewSessionForm {
    cockpit: Entity<Cockpit>,
    task: Entity<TextareaState>,
    project: Option<ProjectId>,
    link: Option<TaskLink>,
    choices: Choices,
    place: Place,
    branch: Entity<InputState>,
    offered_branch: Option<String>,
    from: Option<CommitId>,
    issue: Option<Sighted>,
    left: Option<String>,
    picks: Option<Picks>,
    several: Option<Several>,
    setup: bool,
    waiting: Option<Coming>,
    hurried: Option<String>,
    every_choice: bool,
    mend_focus: FocusHandle,
    start_focus: FocusHandle,
    cancel_focus: FocusHandle,
    _watching: Watching,
    _subscriptions: [Subscription; 3],
}

pub fn open(
    cockpit: &Entity<Cockpit>,
    project: Option<ProjectId>,
    window: &mut Window,
    cx: &mut App,
) {
    if !demo::is_waiting(cx) && demo::refuses(window, cx) {
        return;
    }
    let form = cx.new(|cx| NewSessionForm::new(cockpit.clone(), project, window, cx));
    show(form, window, cx);
}

pub fn open_with(
    cockpit: &Entity<Cockpit>,
    project: Option<ProjectId>,
    task: &str,
    window: &mut Window,
    cx: &mut App,
) {
    *cx.default_global::<Written>() = Written {
        words: task.to_owned(),
        issue: None,
    };
    open(cockpit, project, window, cx);
}

pub fn open_with_a_task(
    cockpit: &Entity<Cockpit>,
    project: ProjectId,
    words: &str,
    window: &mut Window,
    cx: &mut App,
) {
    if demo::refuses(window, cx) {
        return;
    }
    let form = cx.new(|cx| NewSessionForm::new(cockpit.clone(), Some(project), window, cx));
    let task = form.read(cx).task.clone();
    task.update(cx, |task, cx| task.set_value(words.to_owned(), window, cx));
    show(form, window, cx);
}

pub fn open_from(
    cockpit: &Entity<Cockpit>,
    project: ProjectId,
    from: CommitId,
    window: &mut Window,
    cx: &mut App,
) {
    if demo::refuses(window, cx) {
        return;
    }
    let form = cx.new(|cx| {
        let mut form = NewSessionForm::new(cockpit.clone(), Some(project), window, cx);
        form.from = Some(from);
        form.place = Place::Worktree;
        form
    });
    let branch = form.read(cx).branch.clone();
    show(form, window, cx);
    window.defer(cx, move |window, cx| {
        branch.update(cx, |branch, cx| branch.focus(window, cx));
    });
}

pub fn show(form: Entity<NewSessionForm>, window: &mut Window, cx: &mut App) {
    let opened = form.clone();
    window.open_dialog(cx, move |dialog, window, cx| {
        let (confirmed, dismissed) = (form.clone(), form.clone());
        let answers = form.update(cx, |form, cx| form.answers(cx));
        dialogs::form(dialog, say::commands::new_session(), window, cx)
            .on_ok(move |_, window, cx| {
                confirmed.update(cx, |form, cx| form.confirm(window, cx));
                false
            })
            .on_cancel(move |_, _, cx| !dismissed.read(cx).is_waiting())
            .child(form.clone())
            .footer(answers)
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
        let kept = cx.default_global::<Written>();
        let (kept, issue) = (kept.words.clone(), kept.issue.clone());
        let task = cx.new(|cx| {
            TextareaState::new(window, cx)
                .auto_grow(1, TASK_LINES)
                .submit_on_enter(true)
                .placeholder(say::new_session::what_should_claude_do())
                .default_value(kept.clone())
        });
        let subscriptions = [
            cx.subscribe_in(
                &task,
                window,
                |this, task, event: &InputEvent, window, cx| {
                    if matches!(event, InputEvent::Change) {
                        let written = task.read(cx).value().to_string();
                        this.link = task_link::found_in(&written);
                        cx.default_global::<Written>().words = written;
                        this.look_for_an_issue(window, cx);
                        cx.notify();
                    }
                },
            ),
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
            task,
            project,
            link: task_link::found_in(&kept),
            choices: prefs::current(cx).into(),
            place: usual_place(project, cx),
            branch,
            offered_branch: None,
            from: None,
            issue: issue.map(Sighted::taken_before),
            left: None,
            picks: None,
            several: None,
            setup: false,
            waiting: None,
            hurried: None,
            every_choice: layout_memory::current(cx).every_choice,
            mend_focus: cx.focus_handle(),
            start_focus: cx.focus_handle(),
            cancel_focus: cx.focus_handle(),
            _watching: watching,
            _subscriptions: subscriptions,
        };
        form.learn_worktrees(cx);
        form.learn_the_server(cx);
        form.name_the_branch(window, cx);
        form
    }

    pub fn project(&self) -> Option<ProjectId> {
        self.project
    }

    fn is_waiting(&self) -> bool {
        self.waiting.is_some()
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
        if self.is_waiting() {
            return;
        }
        if self.project != Some(project) {
            self.from = None;
            self.left = None;
            self.picks = None;
        }
        self.project = Some(project);
        self.hurried = None;
        self.place = usual_place(self.project, cx);
        self.learn_worktrees(cx);
        self.looks_before(cx);
        self.learn_the_server(cx);
        cx.notify();
    }

    pub fn choose(&mut self, change: impl FnOnce(&mut Choices), cx: &mut Context<Self>) {
        if self.is_waiting() {
            return;
        }
        change(&mut self.choices);
        cx.notify();
    }

    pub fn set_place(&mut self, place: Place, cx: &mut Context<Self>) {
        if self.is_waiting() {
            return;
        }
        self.place = place;
        self.hurried = None;
        cx.notify();
    }

    fn focus_after_place(&self, place: Place, window: &mut Window, cx: &mut Context<Self>) {
        match place {
            Place::Worktree => self
                .branch
                .update(cx, |branch, cx| branch.focus(window, cx)),
            Place::Folder if window.last_input_was_keyboard() => {}
            Place::Folder if self.takes_a_task() => self.task.focus_handle(cx).focus(window, cx),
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
        if self.is_waiting() {
            return;
        }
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
        if self.takes_a_task() {
            return Some(self.task.focus_handle(cx));
        }
        self.can_start(cx).then(|| self.start_focus.clone())
    }

    fn leaves_the_task(&self, cx: &App) -> bool {
        !self.takes_a_task() && !self.task.read(cx).value().trim().is_empty()
    }

    fn takes_a_task(&self) -> bool {
        self.choices.agent == AgentKind::Claude
    }

    fn written_task(&self, cx: &App) -> Option<String> {
        let written = self.task.read(cx).value().trim().to_owned();
        (self.takes_a_task() && !written.is_empty()).then_some(written)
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
        if demo::is_waiting(cx) {
            return None;
        }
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
}
