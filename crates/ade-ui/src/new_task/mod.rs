mod added;
mod routine;
mod told;
mod view;
mod when;

use ade_core::{
    AfterRule, DraftRefused, ProjectId, QueueDo, QueueDraft, QueueTaskId, QueuedTask, RoutineDays,
    RoutineId, TaskAfter, TaskCheck, TaskPlace, time,
};
use ade_words as say;
use chrono::{DateTime, Local, Utc};
use gpui_kit::component::WindowExt as _;
use gpui_kit::component::input::{InputEvent, InputState, TextareaState};
use gpui_kit::prelude::*;
use gpui_kit::{App, Context, Entity, SharedString, Subscription, Window};

use crate::cockpit::{CenterView, Choices, Cockpit};
use crate::{demo, dialogs, layout_memory, prefs};

const TASK_LINES: usize = 10;
const LEAST_LINES: usize = 3;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Start {
    WhenFree,
    After(AfterRule),
    At,
    Repeats,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Place {
    NewCopy,
    SameCopy,
    Folder,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Check {
    Project,
    Own,
    Nothing,
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum Purpose {
    Add,
    Edit(QueueTaskId),
    Again(QueueTaskId, Box<QueueDraft>),
    Reschedule(RoutineId),
}

pub struct NewTaskForm {
    cockpit: Entity<Cockpit>,
    purpose: Purpose,
    text: Entity<TextareaState>,
    own_check: Entity<InputState>,
    clock: Entity<InputState>,
    hour: Entity<InputState>,
    days: RoutineDays,
    project: Option<ProjectId>,
    choices: Choices,
    every_choice: bool,
    place: Place,
    check: Check,
    start: Start,
    before: Option<QueueTaskId>,
    opened_at: DateTime<Utc>,
    is_sending: bool,
    problem: Option<SharedString>,
    _subscriptions: Vec<Subscription>,
}

pub fn open(cockpit: &Entity<Cockpit>, window: &mut Window, cx: &mut App) {
    let put_by = cockpit.update(cx, |cockpit, _| cockpit.takes_the_draft_put_by());
    show(cockpit, Purpose::Add, put_by, window, cx);
}

pub fn edit(cockpit: &Entity<Cockpit>, id: QueueTaskId, window: &mut Window, cx: &mut App) {
    let task = cockpit.read(cx).state().queue().task(id).cloned();
    if let Some(task) = task.filter(|task| task.step.may_be_changed()) {
        show(cockpit, Purpose::Edit(id), Some(task.draft()), window, cx);
    }
}

pub fn again(cockpit: &Entity<Cockpit>, task: &QueuedTask, window: &mut Window, cx: &mut App) {
    let draft = task.draft();
    let purpose = Purpose::Again(task.id, Box::new(draft.clone()));
    show(cockpit, purpose, Some(draft), window, cx);
}

pub fn reschedule(cockpit: &Entity<Cockpit>, id: RoutineId, window: &mut Window, cx: &mut App) {
    let known = cockpit.read(cx).state().queue().routine(id).cloned();
    if let Some(known) = known {
        let draft = Some(known.draft.task.clone());
        show(cockpit, Purpose::Reschedule(id), draft, window, cx);
    }
}

fn show(
    cockpit: &Entity<Cockpit>,
    purpose: Purpose,
    draft: Option<QueueDraft>,
    window: &mut Window,
    cx: &mut App,
) {
    if !cockpit.read(cx).has_a_queue() {
        if !demo::refuses(window, cx) {
            cockpit.update(cx, |cockpit, cx| cockpit.has_nobody_to_queue_with(cx));
        }
        return;
    }
    let title = match purpose {
        Purpose::Add => say::queue::new_task(),
        Purpose::Edit(_) => say::queue::change_task(),
        Purpose::Again(..) => say::queue::again(),
        Purpose::Reschedule(_) => say::queue::change_schedule(),
    };
    let form = cx.new(|cx| NewTaskForm::new(cockpit.clone(), purpose, draft, window, cx));
    let (text, project) = (form.read(cx).text.clone(), form.read(cx).project);
    cockpit.update(cx, |cockpit, cx| {
        cockpit.looks_where_claude_was_opened(project, cx);
    });
    window.open_dialog(cx, move |dialog, window, cx| {
        let confirmed = form.clone();
        let answers = form.update(cx, |form, cx| form.answers(cx));
        dialogs::form(dialog, title, window, cx)
            .on_ok(move |_, window, cx| {
                confirmed.update(cx, |form, cx| form.send(window, cx));
                false
            })
            .child(form.clone())
            .footer(answers)
    });
    text.update(cx, |text, cx| text.focus(window, cx));
}

impl NewTaskForm {
    fn new(
        cockpit: Entity<Cockpit>,
        purpose: Purpose,
        draft: Option<QueueDraft>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let view = cockpit.read(cx);
        let opened = match view.view() {
            CenterView::Project(project) => Some(project),
            _ => None,
        };
        let project = draft.as_ref().map(|draft| draft.project_id).or(opened);
        let project = project
            .or_else(|| view.selected_project().map(|project| project.id))
            .or_else(|| view.state().projects().first().map(|project| project.id));
        let mut choices: Choices = prefs::current(cx).into();
        let (mut place, mut start, mut before) = (Place::NewCopy, Start::WhenFree, None);
        let mut check = match project.is_some_and(|id| !view.approved_checks(id).is_empty()) {
            true => Check::Project,
            false => Check::Nothing,
        };
        let (mut text, mut command, mut clock) = Default::default();
        if let Some(draft) = draft {
            (choices.model, choices.effort) = (draft.model, draft.effort);
            choices.mode = draft.mode;
            place = match draft.place {
                TaskPlace::NewCopy => Place::NewCopy,
                TaskPlace::SameCopy(_) => Place::SameCopy,
                TaskPlace::Main => Place::Folder,
            };
            match draft.after {
                TaskAfter::Now => {}
                TaskAfter::Task(id, rule) => (start, before) = (Start::After(rule), Some(id)),
                TaskAfter::Time(at) => {
                    start = Start::At;
                    clock = at.with_timezone(&Local).format("%H:%M").to_string();
                }
            }
            check = match draft.check {
                TaskCheck::Project => Check::Project,
                TaskCheck::Own(own) => {
                    command = own;
                    Check::Own
                }
                TaskCheck::None => Check::Nothing,
            };
            text = draft.text;
        }
        let text: Entity<TextareaState> = cx.new(|cx| {
            TextareaState::new(window, cx)
                .auto_grow(LEAST_LINES, TASK_LINES)
                .submit_on_enter(true)
                .placeholder(say::new_session::what_should_claude_do())
                .default_value(text)
        });
        let field =
            |value: String, hint: &'static str, window: &mut Window, cx: &mut Context<Self>| {
                cx.new(|cx| {
                    InputState::new(window, cx)
                        .placeholder(hint)
                        .default_value(value)
                })
            };
        let (mut days, mut hour) = (RoutineDays::default(), routine::USUAL_HOUR.to_owned());
        if let Purpose::Reschedule(id) = purpose
            && let Some(known) = cockpit.read(cx).state().queue().routine(id)
        {
            start = Start::Repeats;
            days = known.draft.days;
            hour = known.draft.clock.format("%H:%M").to_string();
        }
        let hour = field(hour, routine::USUAL_HOUR, window, cx);
        let own_check = field(command, say::queue::like_a_check(), window, cx);
        let clock = field(clock, "02:00", window, cx);
        let redraws =
            |_: &mut Self, _: Entity<InputState>, _: &InputEvent, cx: &mut Context<Self>| {
                cx.notify();
            };
        let subscriptions = vec![
            cx.observe(&cockpit, |_, _, cx| cx.notify()),
            cx.subscribe(&own_check, redraws),
            cx.subscribe(&clock, redraws),
            cx.subscribe(&hour, redraws),
            cx.subscribe(&text, |form, _, event: &InputEvent, cx| {
                if matches!(event, InputEvent::Change) {
                    form.problem = None;
                    cx.notify();
                }
            }),
        ];
        Self {
            cockpit,
            purpose,
            text,
            own_check,
            clock,
            hour,
            days,
            project,
            choices,
            every_choice: layout_memory::current(cx).every_choice,
            place,
            check,
            start,
            before,
            opened_at: time::now(),
            is_sending: false,
            problem: None,
            _subscriptions: subscriptions,
        }
    }

    fn takes_the_project(&mut self, project: ProjectId, cx: &mut Context<Self>) {
        self.project = Some(project);
        self.cockpit.update(cx, |cockpit, cx| {
            cockpit.looks_where_claude_was_opened(Some(project), cx);
        });
        cx.notify();
    }

    fn written(&self, cx: &App) -> String {
        self.text.read(cx).value().trim().to_owned()
    }

    fn time(&self, cx: &App) -> Option<DateTime<Utc>> {
        let clock = when::clock_in(&self.clock.read(cx).value())?;
        when::next(clock, &Local::now())
    }

    fn task_above(&self, cx: &App) -> Option<QueueTaskId> {
        let own = match self.purpose {
            Purpose::Edit(id) => Some(id),
            Purpose::Add | Purpose::Again(..) | Purpose::Reschedule(_) => None,
        };
        let queue = self.cockpit.read(cx).state().queue();
        let is_other = |id: &QueueTaskId| Some(*id) != own;
        let named = self.before.filter(|id| queue.task(*id).is_some());
        named.or_else(|| queue.not_over().map(|task| task.id).filter(is_other).last())
    }

    fn may_share_a_copy(&self, cx: &App) -> bool {
        let queue = self.cockpit.read(cx).state().queue();
        let above = self.task_above(cx).and_then(|id| queue.task(id));
        let is_after = matches!(self.start, Start::After(_));
        is_after && above.is_some_and(|task| Some(task.project_id) == self.project)
    }

    fn draft(&self, cx: &App) -> Result<QueueDraft, &'static str> {
        let project = self.project.ok_or_else(say::queue::refused_no_project)?;
        let mut draft = QueueDraft::new(project, self.written(cx));
        if draft.text.is_empty() {
            return Err(say::queue::refused_empty());
        }
        let above = || {
            let above = self.task_above(cx);
            above.ok_or_else(say::queue::refused_unknown)
        };
        draft.after = match self.start {
            Start::WhenFree | Start::Repeats => TaskAfter::Now,
            Start::After(rule) => TaskAfter::Task(above()?, rule),
            Start::At => TaskAfter::Time(self.time(cx).ok_or_else(say::queue::refused_time)?),
        };
        draft.place = match self.place {
            _ if self.is_on_a_schedule() => TaskPlace::NewCopy,
            Place::NewCopy => TaskPlace::NewCopy,
            Place::SameCopy if self.may_share_a_copy(cx) => TaskPlace::SameCopy(above()?),
            Place::SameCopy => TaskPlace::NewCopy,
            Place::Folder => TaskPlace::Main,
        };
        draft.check = match self.check {
            Check::Project => TaskCheck::Project,
            Check::Own => {
                let command = self.own_check.read(cx).value().trim().to_owned();
                if command.is_empty() {
                    return Err(say::queue::refused_no_check());
                }
                TaskCheck::Own(command)
            }
            Check::Nothing => TaskCheck::None,
        };
        draft.model = self.choices.model;
        draft.effort = self.choices.effort;
        draft.mode = self.choices.mode;
        Ok(draft)
    }

    fn wants(&self, cx: &App) -> Result<QueueDo, &'static str> {
        if self.is_on_a_schedule() {
            return self.wants_a_schedule(cx);
        }
        let draft = self.draft(cx)?;
        Ok(match &self.purpose {
            Purpose::Edit(id) => QueueDo::Edit(*id, draft),
            Purpose::Again(id, before) if **before == draft => QueueDo::Again(*id),
            _ => QueueDo::Add(draft),
        })
    }

    fn send(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.is_sending || self.written(cx).is_empty() {
            return;
        }
        let wants = match self.wants(cx) {
            Ok(wants) => wants,
            Err(why) => {
                self.problem = Some(why.into());
                cx.notify();
                return;
            }
        };
        self.is_sending = true;
        cx.notify();
        let answer = self
            .cockpit
            .update(cx, |it, cx| it.asks_the_queue(wants, cx));
        cx.spawn_in(window, async move |form, cx| {
            let answer = answer.await;
            let _ = form.update_in(cx, |form, window, cx| form.hears(answer, window, cx));
        })
        .detach();
    }

    fn hears(
        &mut self,
        answer: Option<Result<(), DraftRefused>>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.is_sending = false;
        self.problem = match answer {
            Some(Ok(())) => None,
            Some(Err(why)) => Some(crate::cockpit::why_refused(why).into()),
            None => Some(say::queue::not_added().into()),
        };
        if self.problem.is_none() {
            match self.purpose {
                Purpose::Add => self.text.update(cx, |text, cx| {
                    text.set_value("", window, cx);
                    text.focus(window, cx);
                }),
                Purpose::Edit(_) | Purpose::Again(..) | Purpose::Reschedule(_) => {
                    window.close_dialog(cx);
                }
            }
        }
        cx.notify();
    }
}
