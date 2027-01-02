use ade_core::veil::{KEY, Values};
use ade_core::{LidHold, PermissionMode, ProjectId, QueueDraft};
use ade_words as say;
use gpui_kit::component::button::Button;
use gpui_kit::component::{ActiveTheme, WindowExt as _, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{App, Context, Div, Role, SharedString, TestSupportExt, Window, div};

use super::list::List;
use super::{Check, NewTaskForm, Purpose};
use crate::cockpit::PutBy;
use crate::folio::labelled;
use crate::ids;
use crate::page::hint;
use crate::prefs;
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
        let is_unchecked = self.check == Check::Nothing;
        let is_kept = self.is_on_a_schedule();
        self.problem.clone().or_else(|| {
            let told = match () {
                () if was_forgotten => say::queue::key_was_forgotten(),
                () if is_kept && self.holds_a_key(cx) => say::queue::schedule_holds_no_key(),
                () if self.holds_a_key(cx) => say::queue::looks_like_a_key(),
                () if self.choices.mode == PermissionMode::Plan => say::queue::stops_with_a_plan(),
                () if is_kept => return self.told_of_the_runs(is_unchecked, cx),
                () if is_unchecked => say::queue::nothing_is_checked(),
                () => return None,
            };
            Some(told.into())
        })
    }

    fn unopened(&self, cx: &App) -> Option<ProjectId> {
        let cockpit = self.cockpit.read(cx);
        let project = self.project.filter(|_| self.problem.is_none())?;
        cockpit
            .claude_waits_to_be_opened_in(project)
            .then_some(project)
    }

    fn project_without_checks(&self, cx: &App) -> Option<ProjectId> {
        let project = self.project.filter(|_| self.check == Check::Project)?;
        let cockpit = self.cockpit.read(cx);
        let is_known = cockpit.setup(project).is_some();
        let has_none = cockpit.approved_checks(project).is_empty();
        (is_known && has_none).then_some(project)
    }

    pub(super) fn without_checks(&self, cx: &Context<Self>) -> Option<Div> {
        let project = self.project_without_checks(cx)?;
        let told = SharedString::from(say::queue::project_has_no_checks());
        let adds = Button::new(ids::NEW_TASK_ADDS_CHECKS)
            .label(say::proof::add_checks())
            .word(cx.theme().foreground, cx)
            .ml(-press::PAD)
            .on_click(cx.listener(move |form, _, window, cx| {
                match form.purpose {
                    Purpose::Add => form.puts_itself_by(project, window, cx),
                    _ => window.close_dialog(cx),
                }
                form.cockpit
                    .update(cx, |cockpit, cx| cockpit.open_project(project, cx));
            }));
        let line = hint(told.clone(), cx)
            .id(ids::NEW_TASK_WITHOUT_CHECKS)
            .role(Role::Status)
            .aria_label(told)
            .test_support();
        Some(v_flex().w_full().child(line).child(h_flex().child(adds)))
    }

    fn puts_itself_by(&mut self, project: ProjectId, window: &mut Window, cx: &mut Context<Self>) {
        let written = self.written(cx);
        let draft = self
            .draft(cx)
            .unwrap_or_else(|_| QueueDraft::new(project, written));
        window.close_dialog(cx);
        if !draft.text.is_empty() {
            let put_by = PutBy {
                draft,
                ticks: self.list.as_ref().map(List::ticks),
                stays_one: self.stays_one,
            };
            self.cockpit
                .update(cx, |cockpit, _| cockpit.puts_the_draft_by(put_by));
        }
    }

    fn opens_claude(&mut self, project: ProjectId, window: &mut Window, cx: &mut Context<Self>) {
        self.puts_itself_by(project, window, cx);
        self.cockpit.update(cx, |cockpit, cx| {
            cockpit.opens_claude_in(project, window, cx);
        });
    }

    pub(super) fn told(&self, cx: &Context<Self>) -> Option<Div> {
        let unopened = self.unopened(cx);
        let needs = || (!self.has_an_hour()).then(|| self.what_the_mac_needs(cx).into());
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

impl NewTaskForm {
    pub(super) fn what_the_mac_needs(&self, cx: &App) -> &'static str {
        let lid = self.cockpit.read(cx).state().queue().rules().lid;
        let may_be_closed = matches!(lid, LidHold::Rests | LidHold::Holds);
        match prefs::read(cx).lid_closed && may_be_closed {
            true => say::queue::power_and_any_lid(),
            false => say::queue::lid_and_power(),
        }
    }
}
