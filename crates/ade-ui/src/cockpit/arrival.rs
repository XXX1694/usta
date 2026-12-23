use std::sync::Arc;

use ade_core::{Project, ProjectId};
use gpui_kit::{Context, Window};

use super::{CenterView, Cockpit};
use crate::prefs;
use crate::shortcuts::FocusComposer;

#[derive(Debug, Default)]
pub(super) struct Arrival {
    project: Option<ProjectId>,
    reading: bool,
    alone: bool,
}

impl Cockpit {
    pub fn is_reading_the_store(&self) -> bool {
        self.arrival.reading
    }

    pub fn read_the_store(&mut self, reading: bool, cx: &mut Context<Self>) {
        self.arrival.reading = reading;
        self.keep_looking(cx);
        cx.notify();
    }

    pub fn is_arriving(&self) -> bool {
        self.state.active_sessions().next().is_none()
            && (self.state.projects().is_empty() || self.first_project().is_some())
    }

    pub fn arrive_alone(&mut self, cx: &mut Context<Self>) {
        if !std::mem::replace(&mut self.arrival.alone, true) {
            cx.notify();
        }
    }

    pub(super) fn arrives_alone(&self) -> bool {
        self.arrival.alone && self.view == CenterView::Home && self.is_arriving()
    }

    pub fn first_project(&self) -> Option<&Arc<Project>> {
        if let Some(chosen) = self.arrival.project {
            return self.state.project(chosen);
        }
        let [only] = self.state.projects() else {
            return None;
        };
        let untouched = self.state.sessions().is_empty()
            && self.earlier_count(only.id, false) == 0
            && self.earlier_count(only.id, true) == 0;
        (untouched && self.readiness().next_step().is_some()).then_some(only)
    }

    pub fn choose_first_project(&mut self, project: ProjectId, cx: &mut Context<Self>) {
        self.arrival.project = Some(project);
        self.keep_looking(cx);
        cx.notify();
    }

    pub fn begin_when_ready(&mut self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        let Some(project) = self.first_project().map(|project| project.id) else {
            return false;
        };
        self.arrival.project = Some(project);
        if !self.readiness().is_ready() || self.open_step(cx).is_some() {
            return false;
        }
        self.arrival.project = None;
        let choices = prefs::current(cx).into();
        let began = self.start_session(project, choices, window, cx).is_some();
        window.defer(cx, |window, cx| {
            window.dispatch_action(Box::new(FocusComposer), cx);
        });
        began
    }
}
