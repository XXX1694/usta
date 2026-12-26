use ade_core::veil::{KEY, Values};
use ade_core::{PermissionMode, ProjectId, QueueDraft};
use ade_words as say;
use gpui_kit::component::button::Button;
use gpui_kit::component::{ActiveTheme, WindowExt as _, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{App, Context, Div, Role, SharedString, TestSupportExt, Window, div};

use super::{Check, NewTaskForm};
use crate::folio::labelled;
use crate::ids;
use crate::page::hint;
use crate::tokens::{press, space};
use crate::words::Words as _;

impl NewTaskForm {
    pub(super) fn holds_a_key(&self, cx: &App) -> bool {
        let own_check = self.own_check.read(cx).value();
        let own_check = own_check.as_ref();
        let written = [self.written(cx), own_check.to_owned()];
        let is_a_key = |text: &String| Values::default().veiled(text).is_some();
        written.iter().any(is_a_key)
    }

    fn warning(&self, cx: &App) -> Option<SharedString> {
        let own_check = self.own_check.read(cx).value();
        let was_forgotten = self.written(cx).contains(KEY) || own_check.contains(KEY);
        let has_checks = self
            .project
            .is_some_and(|id| !self.cockpit.read(cx).approved_checks(id).is_empty());
        let is_unchecked = match self.check {
            Check::Project => !has_checks,
            Check::Own => false,
            Check::Nothing => true,
        };
        let is_kept = self.is_on_a_schedule();
        let problem = self.problem.clone().filter(|_| !self.is_about_the_hour());
        problem.or_else(|| {
            let told = match () {
                () if was_forgotten => say::queue::key_was_forgotten(),
                () if is_kept && self.holds_a_key(cx) => say::queue::schedule_holds_no_key(),
                () if self.holds_a_key(cx) => say::queue::looks_like_a_key(),
                () if self.choices.mode == PermissionMode::Plan => say::queue::stops_with_a_plan(),
                () if is_kept => return self.first_run(cx),
                () if is_unchecked => say::queue::nothing_is_checked(),
                () => return None,
            };
            Some(told.into())
        })
    }

    fn unopened(&self, cx: &App) -> Option<ProjectId> {
        let cockpit = self.cockpit.read(cx);
        let is_calm = self.problem.is_none() || self.is_about_the_hour();
        let project = self.project.filter(|_| is_calm)?;
        cockpit
            .claude_waits_to_be_opened_in(project)
            .then_some(project)
    }

    fn opens_claude(&mut self, project: ProjectId, window: &mut Window, cx: &mut Context<Self>) {
        let written = self.written(cx);
        let draft = self
            .draft(cx)
            .unwrap_or_else(|_| QueueDraft::new(project, written));
        let cockpit = self.cockpit.clone();
        window.close_dialog(cx);
        cockpit.update(cx, |cockpit, cx| {
            if !draft.text.is_empty() {
                cockpit.puts_the_draft_by(draft);
            }
            cockpit.opens_claude_in(project, window, cx);
        });
    }

    pub(super) fn told(&self, cx: &Context<Self>) -> Option<Div> {
        let unopened = self.unopened(cx);
        let needs = || (!self.has_an_hour()).then(|| say::queue::lid_and_power().into());
        let told = match unopened {
            Some(_) => say::queue::never_opened().into(),
            None => self.warning(cx).or_else(needs)?,
        };
        let line = div().id(ids::NEW_TASK_TOLD).role(Role::Status);
        let line = line.aria_label(told.clone()).child(hint(told, cx));
        let opens = unopened.map(|project| {
            Button::new(ids::NEW_TASK_OPENS_CLAUDE)
                .label(say::queue::open_it_now())
                .word(cx.theme().foreground, cx)
                .ml(-press::PAD)
                .on_click(cx.listener(move |form, _, window, cx| {
                    form.opens_claude(project, window, cx);
                }))
        });
        let told = v_flex()
            .w_full()
            .child(line.test_support())
            .children(opens.map(|opens| h_flex().child(opens)));
        Some(labelled("", told, cx).pt(space::S2))
    }
}
