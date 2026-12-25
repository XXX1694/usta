use ade_core::PermissionMode;
use ade_core::veil::{KEY, Values};
use ade_words as say;
use gpui_kit::prelude::*;
use gpui_kit::{App, Div, Role, SharedString, TestSupportExt, div};

use super::{Check, NewTaskForm};
use crate::folio::labelled;
use crate::ids;
use crate::page::hint;
use crate::tokens::space;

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
        self.problem.clone().or_else(|| {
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

    pub(super) fn told(&self, cx: &App) -> Div {
        let told = self
            .warning(cx)
            .unwrap_or_else(|| say::queue::lid_and_power().into());
        let line = div().id(ids::NEW_TASK_TOLD).role(Role::Status);
        let line = line.aria_label(told.clone()).child(hint(told, cx));
        labelled("", line.test_support(), cx).pt(space::S2)
    }
}
