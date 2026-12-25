use ade_core::ProjectId;
use ade_project::{Check, Gates};
use ade_words as say;
use gpui_kit::component::input::InputState;
use gpui_kit::{App, Context, Entity, Window};

use super::{ProjectView, field, written};
use crate::cockpit::Saved;

pub(super) struct CheckFields {
    pub(super) name: Entity<InputState>,
    pub(super) command: Entity<InputState>,
}

impl CheckFields {
    pub(super) fn new(window: &mut Window, cx: &mut Context<ProjectView>) -> Self {
        Self {
            name: field(say::project::name(), window, cx),
            command: field(say::project::command(), window, cx),
        }
    }

    pub(super) fn typed(&self, cx: &App) -> Option<Check> {
        let (name, command) = (written(&self.name, cx), written(&self.command, cx));
        (!name.is_empty() && !command.is_empty()).then(|| Check::new(name, command))
    }

    fn is_blank(&self, cx: &App) -> bool {
        written(&self.name, cx).is_empty() && written(&self.command, cx).is_empty()
    }

    fn write(&self, name: &str, command: &str, window: &mut Window, cx: &mut Context<ProjectView>) {
        for (state, text) in [(&self.name, name), (&self.command, command)] {
            state.update(cx, |state, cx| {
                state.set_value(text.to_owned(), window, cx);
            });
        }
    }
}

impl ProjectView {
    fn change_checks(
        &mut self,
        project: ProjectId,
        change: impl FnOnce(&mut Gates) + Send + 'static,
        cx: &mut Context<Self>,
    ) -> Saved {
        self.cockpit.update(cx, |cockpit, cx| {
            cockpit.change_checks(project, false, change, cx)
        })
    }

    pub fn add_check(&mut self, project: ProjectId, window: &mut Window, cx: &mut Context<Self>) {
        let Some(check) = self.forms.checks.typed(cx) else {
            return;
        };
        self.forms.checks.write("", "", window, cx);
        let added = check.clone();
        let saved = self.change_checks(project, |gates| gates.checks.push(added), cx);
        cx.spawn_in(window, async move |this, cx| {
            if saved.await.unwrap_or_default() {
                return;
            }
            this.update_in(cx, |this, window, cx| {
                this.give_back(project, &check, window, cx);
            })
            .ok();
        })
        .detach();
    }

    fn give_back(
        &mut self,
        project: ProjectId,
        check: &Check,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if let Some(forms) = self.forms_of(project)
            && forms.checks.is_blank(cx)
        {
            forms.checks.write(&check.name, &check.run, window, cx);
        }
    }

    pub fn remove_check(&mut self, project: ProjectId, name: &str, cx: &mut Context<Self>) {
        let name = name.to_owned();
        self.change_checks(
            project,
            move |gates| gates.checks.retain(|check| check.name != name),
            cx,
        );
    }

    pub fn set_retries(&mut self, project: ProjectId, retries: u32, cx: &mut Context<Self>) {
        self.change_checks(project, move |gates| gates.retries = retries, cx);
    }

    pub fn set_time_limit(&mut self, project: ProjectId, seconds: u64, cx: &mut Context<Self>) {
        self.change_checks(project, move |gates| gates.timeout_seconds = seconds, cx);
    }

    pub fn use_suggested_checks(&mut self, project: ProjectId, cx: &mut Context<Self>) {
        let Some(setup) = self.cockpit.read(cx).setup(project) else {
            return;
        };
        let suggested = setup.suggestion.checks.clone();
        self.cockpit.update(cx, |cockpit, cx| {
            cockpit.change_checks(project, true, |gates| gates.checks = suggested, cx)
        });
    }

    pub fn approve_checks(&mut self, project: ProjectId, cx: &mut Context<Self>) {
        let Some(setup) = self.cockpit.read(cx).setup(project).cloned() else {
            return;
        };
        let seen = setup.config.gates.clone();
        self.cockpit
            .update(cx, |cockpit, cx| cockpit.approve_checks(project, seen, cx));
    }

    pub fn revoke_checks(&mut self, project: ProjectId, cx: &mut Context<Self>) {
        self.cockpit
            .update(cx, |cockpit, cx| cockpit.revoke_checks(project, cx));
    }
}
