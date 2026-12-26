use std::sync::Arc;
use std::time::Duration;

use ade_bridge::readiness::ClaudeCode;
use ade_core::{AgentKind, Project, ProjectId};
use gpui_kit::{App, Context, Task, Window};
use tokio::sync::watch;

use super::{CenterView, Cockpit};
use crate::prefs;
use crate::shortcuts::FocusComposer;

const A_MOMENT: Duration = Duration::from_secs(1);

#[derive(Debug, Default)]
pub(super) struct Arrival {
    project: Option<ProjectId>,
    reading: bool,
    copying: bool,
    tells_of_a_copy: Option<Task<()>>,
    without_an_account: bool,
}

impl Cockpit {
    pub fn is_reading_the_store(&self) -> bool {
        self.arrival.reading
    }

    pub fn read_the_store(&mut self, reading: bool, cx: &mut Context<Self>) {
        self.arrival.reading = reading;
        self.arrival.copying = false;
        self.arrival.tells_of_a_copy = None;
        self.keep_looking(cx);
        cx.notify();
    }

    pub fn is_copying_the_store(&self) -> bool {
        self.arrival.copying
    }

    pub fn tell_of_a_copy(&mut self, mut copies: watch::Receiver<bool>, cx: &mut Context<Self>) {
        self.arrival.tells_of_a_copy = Some(cx.spawn(async move |this, cx| {
            if copies.wait_for(|begun| *begun).await.is_err() {
                return;
            }
            cx.background_executor().timer(A_MOMENT).await;
            this.update(cx, |this, cx| {
                this.arrival.copying = this.arrival.reading;
                cx.notify();
            })
            .ok();
        }));
    }

    pub fn is_arriving(&self) -> bool {
        self.state.active_sessions().next().is_none()
            && (self.state.projects().is_empty() || self.first_project().is_some())
    }

    pub fn shows_the_arrival(&self) -> bool {
        self.view == CenterView::Home && self.is_arriving()
    }

    pub fn shows_first_tasks(&self, cx: &App) -> bool {
        self.selected_session().is_some_and(|session| {
            session.agent == AgentKind::Claude && self.has_agent(session.id, cx)
        })
    }

    pub fn first_project(&self) -> Option<&Arc<Project>> {
        if let Some(chosen) = self.arrival.project {
            return self.state.project(chosen);
        }
        let [_] = self.state.projects() else {
            return None;
        };
        let only = self.project_before_any_session();
        only.filter(|_| self.readiness().next_step().is_some())
    }

    pub fn project_before_any_session(&self) -> Option<&Arc<Project>> {
        let projects = self.state.projects().iter();
        let is_untouched = |project: &Arc<Project>| {
            let mut counts = [false, true].into_iter();
            counts.all(|archived| self.earlier_count(project.id, archived) == 0)
        };
        let nobody_worked = self.state.sessions().is_empty() && projects.clone().all(is_untouched);
        let newest = projects.max_by_key(|project| project.created_at);
        newest.filter(|_| nobody_worked)
    }

    pub fn choose_first_project(&mut self, project: ProjectId, cx: &mut Context<Self>) {
        self.arrival.project = Some(project);
        self.keep_looking(cx);
        cx.notify();
    }

    pub fn goes_on_without_an_account(&self) -> bool {
        self.arrival.without_an_account
    }

    pub fn go_on_without_an_account(&mut self, cx: &mut Context<Self>) {
        self.arrival.without_an_account = true;
        cx.notify();
    }

    fn may_begin(&self) -> bool {
        let readiness = self.readiness();
        let has_claude = matches!(readiness.claude, ClaudeCode::Found(_));
        readiness.is_ready() || has_claude && self.arrival.without_an_account
    }

    pub fn begin_when_ready(&mut self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        let Some(project) = self.first_project().map(|project| project.id) else {
            return false;
        };
        self.arrival.project = Some(project);
        if !self.may_begin() || self.open_step(cx).is_some() {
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
