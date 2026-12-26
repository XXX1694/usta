use ade_core::{Begins, ProjectId, SessionId};
use gpui_kit::component::WindowExt as _;
use gpui_kit::{App, Context, Entity, Window};

use super::place::remember_the_place;
use super::{NewSessionForm, Place, Written};
use crate::cockpit::{Availability, SlotStart};
use crate::session::opens_a_chapter;
use crate::tokens::waits;
use crate::{demo, flight};

#[derive(Clone, Copy)]
pub(super) struct Coming {
    project: ProjectId,
    session: SessionId,
    takes_the_task: bool,
}

pub(super) fn by_itself(form: &Entity<NewSessionForm>, window: &Window, cx: &App) {
    if !demo::is_waiting(cx) {
        return;
    }
    let given = form.read(cx).written_task(cx);
    let form = form.downgrade();
    window
        .spawn(cx, async move |cx| {
            cx.background_executor()
                .timer(waits::DEMO_BEGINS_BY_ITSELF)
                .await;
            let begins = |form: &mut NewSessionForm, window: &mut Window, cx: &mut Context<_>| {
                if demo::is_waiting(cx) && form.written_task(cx) == given {
                    form.start(window, cx);
                }
            };
            form.update_in(cx, begins).ok();
        })
        .detach();
}

impl NewSessionForm {
    pub(super) fn mend(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.missing_guest(cx).is_some() {
            self.cockpit
                .update(cx, |cockpit, cx| cockpit.check_readiness(cx));
        } else if let Some(step) = self.in_the_way(cx).and_then(|told| told.step) {
            self.cockpit
                .update(cx, |cockpit, cx| cockpit.take_step(step, window, cx));
        } else if let Some(mend) = self.fault(cx).and_then(|fault| fault.main) {
            let cockpit = self.cockpit.clone();
            window.defer(cx, move |window, cx| mend.run(&cockpit, window, cx));
        }
    }

    pub(super) fn cancel(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !self.is_waiting() {
            window.close_dialog(cx);
        }
    }

    fn waits(&mut self, coming: Option<Coming>, cx: &mut Context<Self>) {
        self.waiting = coming;
        let rests = self.is_waiting();
        self.task
            .update(cx, |task, cx| task.set_disabled(rests, cx));
        self.branch
            .update(cx, |branch, cx| branch.set_disabled(rests, cx));
    }

    fn the_task_takes_off(&self, cx: &mut Context<Self>) {
        let Some(task) = self.whole_task(cx) else {
            return;
        };
        let is_as_written = self.written_task(cx).as_ref() == Some(&task);
        let stands = self.task.read(cx).text_bounds().map(|text| text.origin);
        if let Some(from) = stands.filter(|_| is_as_written && opens_a_chapter(&task)) {
            flight::begins(&task, from, cx);
        }
    }

    pub fn start(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.tries(cx).is_some() {
            return self.start_all(Begins::Now, window, cx);
        }
        if demo::is_waiting(cx) {
            return self.start_the_demo(window, cx);
        }
        let Some(project) = self.project.filter(|_| self.can_start(cx)) else {
            return;
        };
        let choices = self.choices.clone();
        if self.place == Place::Worktree && self.is_looking(cx) {
            self.hurried = Some(self.written_branch(cx));
            return;
        }
        let place = self.place(cx);
        if self.from.is_none() {
            remember_the_place(project, place, cx);
        }
        let task = self.whole_task(cx);
        self.tell_whose_text_it_is(project, cx);
        let takes_the_task = task.is_some();
        if place == Place::Folder {
            self.the_task_takes_off(cx);
            window.close_dialog(cx);
            let started = self.cockpit.update(cx, |cockpit, cx| {
                cockpit.start_with(project, choices, task, window, cx)
            });
            if let Some(session) = started {
                self.link_the_issue(session, cx);
            }
            if takes_the_task && started.is_some() {
                *cx.default_global::<Written>() = Written::default();
            }
            return;
        }
        let wanted = SlotStart {
            project,
            choices,
            branch: self.written_branch(cx),
            from: self.from,
            setup: self.setup && self.setup_command(cx).is_some(),
            task,
        };
        let session = self.cockpit.update(cx, |cockpit, cx| {
            let begins = cockpit.start_in_slot(wanted, window, cx);
            cockpit.comes_in_a_slot().filter(|_| begins)
        });
        let coming = session.map(|session| Coming {
            project,
            session,
            takes_the_task,
        });
        self.waits(coming, cx);
        cx.notify();
    }

    fn start_the_demo(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(task) = self.written_task(cx) else {
            return;
        };
        *cx.default_global::<Written>() = Written::default();
        self.the_task_takes_off(cx);
        window.close_dialog(cx);
        window.defer(cx, move |_, cx| demo::begin(&task, cx));
    }

    pub(super) fn can_start(&self, cx: &App) -> bool {
        if demo::is_waiting(cx) {
            return self.written_task(cx).is_some();
        }
        let view = self.cockpit.read(cx);
        let known = self
            .project
            .is_some_and(|project| view.state().project(project).is_some());
        let unnamed = self.place(cx) == Place::Worktree && self.branch_name(cx).is_empty();
        let held = self.is_held_by_the_project(cx);
        known && !held && !self.agent_missing(cx) && !unnamed && !self.is_waiting()
    }

    pub(super) fn agent_missing(&self, cx: &App) -> bool {
        self.missing_guest(cx).is_some()
            || self.cockpit.read(cx).availability(self.choices.agent) == Availability::Missing
    }

    pub(super) fn follow(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.name_the_branch(window, cx);
        self.look_for_an_issue(window, cx);
        let is_ready = self.hurried.is_some() && !self.is_looking(cx);
        let hurried = self.hurried.take_if(|_| is_ready);
        if hurried.is_some_and(|branch| branch == self.written_branch(cx)) {
            self.start(window, cx);
        }
        let view = self.cockpit.read(cx);
        if let Some(coming) = self.waiting.filter(|_| !view.preparing_slot()) {
            let has_begun = view.state().session(coming.session).is_some();
            let failed = view.slot_fault(coming.project).is_some();
            self.waits(None, cx);
            if has_begun {
                self.link_the_issue(coming.session, cx);
            }
            if has_begun && coming.takes_the_task {
                *cx.default_global::<Written>() = Written::default();
            }
            if !failed {
                if has_begun {
                    self.the_task_takes_off(cx);
                }
                window.close_dialog(cx);
            }
        }
        cx.notify();
    }

    pub(super) fn setup_command(&self, cx: &App) -> Option<String> {
        self.cockpit
            .read(cx)
            .project_setup_command(self.project?)
            .map(str::to_owned)
    }
}
