use ade_core::{AgentKind, Project};
use gpui_kit::component::button::Button;
use gpui_kit::component::checkbox::Checkbox;
use gpui_kit::component::{ActiveTheme, Sizable, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, Context, Div, Role, SharedString, TestSupportExt, Window, div};

use super::{NewSessionForm, Place, TITLE};
use crate::folio::{blank, labelled, measure, parted};
use crate::ids;
use crate::page::hint;
use crate::terminals::agent_program;
use crate::tokens::{Type, press, size, space, width};
use crate::widgets::{Idle as _, mono};
use crate::words::Words as _;

impl NewSessionForm {
    fn chosen(&self, cx: &App) -> Option<Project> {
        let view = self.cockpit.read(cx);
        self.project
            .and_then(|id| view.state().project(id))
            .map(|project| Project::clone(project))
    }

    fn absent(&self, cx: &App) -> Option<String> {
        agent_program(self.choices.agent)
            .filter(|_| self.agent_missing(cx))
            .map(|program| format!("{program} was not found in your login shell"))
    }

    fn base(&self, cx: &App) -> String {
        self.project
            .and_then(|project| self.cockpit.read(cx).worktrees(project))
            .and_then(|known| known.base.clone())
            .unwrap_or_else(|| "the current branch".to_owned())
    }

    fn problem(&self, cx: &App) -> Option<String> {
        self.cockpit
            .read(cx)
            .slot_problem(self.project?)
            .map(str::to_owned)
    }

    fn worktree_rows(&self, cx: &Context<Self>) -> Vec<Div> {
        let name = blank(ids::NEW_SESSION_BRANCH, &self.branch)
            .named("Branch")
            .code();
        let base = hint(format!("from {}", self.base(cx)), cx);
        let branch = h_flex()
            .w_full()
            .gap(space::S3)
            .child(div().flex_1().min_w_0().child(name))
            .child(base.flex_none().max_w(width::NAME).truncate());
        let branch = labelled("Branch", branch, cx);
        let setup = self.setup_command(cx).map(|command| {
            let tick = Checkbox::new(ids::NEW_SESSION_SETUP)
                .small()
                .flex_none()
                .accessibility_label("Run the setup first")
                .checked(self.setup)
                .on_click(cx.listener(|form, checked: &bool, _, cx| {
                    form.set_setup(*checked, cx);
                }));
            let command = mono(SharedString::from(command), cx)
                .flex_1()
                .min_w_0()
                .truncate()
                .text_color(cx.theme().muted_foreground);
            let line = h_flex()
                .w_full()
                .h(size::ROW_SM)
                .gap(space::S3)
                .child(tick)
                .child(command);
            labelled("Setup", line, cx)
        });
        [branch].into_iter().chain(setup).collect()
    }

    fn place_rows(&self, place: Place, cx: &Context<Self>) -> Vec<Div> {
        if !self.offers_worktree(cx) {
            return Vec::new();
        }
        let tabs = h_flex().w_full().child(self.place_field(place, cx));
        let below = (place == Place::Worktree).then(|| self.worktree_rows(cx));
        [labelled("Runs in", tabs, cx)]
            .into_iter()
            .chain(below.into_iter().flatten())
            .collect()
    }

    fn agent_row(&self, cx: &Context<Self>) -> Div {
        let tabs = h_flex().w_full().child(self.agent_field(cx));
        let absent = self.absent(cx).map(|absent| hint(absent, cx));
        labelled("Agent", v_flex().w_full().child(tabs).children(absent), cx)
    }

    fn claude_rows(&self, cx: &Context<Self>) -> Vec<Div> {
        if self.choices.agent != AgentKind::Claude {
            return Vec::new();
        }
        vec![
            labelled("Model", h_flex().child(self.model_field(cx)), cx),
            labelled("Effort", h_flex().child(self.effort_field(cx)), cx),
            labelled("Permissions", h_flex().child(self.mode_field(cx)), cx),
            labelled("Orchestrator", self.orchestrator_field(cx), cx),
        ]
    }

    fn answers(&self, cx: &Context<Self>) -> Div {
        let label = if self.waiting {
            "Preparing…"
        } else {
            "Start"
        };
        let start = Button::new(ids::NEW_SESSION_START)
            .label(label)
            .commit(!self.can_start(cx), cx)
            .track_focus(&self.start_focus)
            .on_click(cx.listener(|form, _, window, cx| form.start(window, cx)));
        let cancel = Button::new(ids::NEW_SESSION_CANCEL)
            .label("Cancel")
            .word(cx.theme().foreground, cx)
            .mr(-press::PAD)
            .track_focus(&self.cancel_focus)
            .idle(cx, self.waiting)
            .on_click(cx.listener(|form, _, window, cx| form.cancel(window, cx)));
        parted(start, Some(cancel.into_any_element()))
    }

    fn problem_line(&self, problem: String, cx: &App) -> AnyElement {
        div()
            .id(ids::NEW_SESSION_PROBLEM)
            .w_full()
            .type_meta()
            .text_color(cx.theme().danger)
            .child(SharedString::from(problem))
            .test_support()
            .into_any_element()
    }
}

impl Render for NewSessionForm {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let chosen = self.chosen(cx);
        let place = self.place(cx);
        let problem = self
            .problem(cx)
            .filter(|_| place == Place::Worktree)
            .map(|problem| self.problem_line(problem, cx));
        let project = h_flex()
            .w_full()
            .child(self.project_field(chosen.as_ref(), cx));
        v_flex()
            .id(ids::NEW_SESSION_FORM)
            .role(Role::Group)
            .aria_label(TITLE)
            .w_full()
            .gap(space::S1)
            .child(labelled("Project", project, cx))
            .children(self.place_rows(place, cx))
            .child(self.agent_row(cx))
            .children(self.claude_rows(cx))
            .child(
                v_flex()
                    .w_full()
                    .pl(measure::LABEL + measure::LABEL_GAP)
                    .pt(space::S4)
                    .gap(space::S3)
                    .children(problem)
                    .child(self.answers(cx)),
            )
            .test_support()
    }
}
