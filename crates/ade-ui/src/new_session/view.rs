use ade_core::{AgentKind, Project};
use gpui_kit::component::button::Button;
use gpui_kit::component::checkbox::Checkbox;
use gpui_kit::component::{ActiveTheme, Sizable, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, Context, Div, Role, SharedString, TestSupportExt, Window, div};

use super::{NewSessionForm, Place, TITLE};
use crate::cockpit::Choices;
use crate::folio::{blank, labelled, measure, parted};
use crate::ids;
use crate::page::hint;
use crate::readiness::mend;
use crate::status::agent_name;
use crate::tokens::{Type, press, size, space, width};
use crate::widgets::{Idle as _, mono};
use crate::words::Words as _;

const CHOICES: &str = "Agent, model, effort and permissions";
const FEWER: &str = "Fewer choices";
const A_COPY: &str = "A separate copy of the project, on a branch of its own";

impl NewSessionForm {
    fn chosen(&self, cx: &App) -> Option<Project> {
        let view = self.cockpit.read(cx);
        self.project
            .and_then(|id| view.state().project(id))
            .map(|project| Project::clone(project))
    }

    fn absent(&self, cx: &App) -> Option<String> {
        let other = self.choices.agent != AgentKind::Claude;
        (other && self.agent_missing(cx))
            .then(|| format!("{} is not on this Mac", agent_name(self.choices.agent)))
    }

    fn summary(&self) -> String {
        let Choices {
            agent,
            mode,
            model,
            effort,
            ..
        } = self.choices;
        match agent {
            AgentKind::Claude => [
                agent_name(agent),
                model.label(),
                effort.label(),
                mode.label(),
            ]
            .join(" · "),
            AgentKind::Codex | AgentKind::Shell => agent_name(agent).to_owned(),
        }
    }

    fn folded_choices(&self, cx: &Context<Self>) -> Div {
        let button = Button::new(ids::NEW_SESSION_CHOICES)
            .label(self.summary())
            .word(cx.theme().foreground, cx)
            .ml(-press::PAD)
            .tooltip(CHOICES)
            .opens(cx)
            .on_click(cx.listener(|form, _, _, cx| form.show_every_choice(true, cx)));
        labelled("Agent", h_flex().w_full().child(button), cx)
    }

    fn choice_rows(&self, cx: &Context<Self>) -> Vec<Div> {
        if !self.every_choice {
            let absent = self
                .absent(cx)
                .map(|absent| labelled("", hint(absent, cx), cx));
            return [self.folded_choices(cx)]
                .into_iter()
                .chain(absent)
                .collect();
        }
        let fewer = Button::new(ids::NEW_SESSION_FEWER)
            .label(FEWER)
            .word(cx.theme().muted_foreground, cx)
            .ml(-press::PAD)
            .on_click(cx.listener(|form, _, _, cx| form.show_every_choice(false, cx)));
        [self.agent_row(cx)]
            .into_iter()
            .chain(self.claude_rows(cx))
            .chain([labelled("", h_flex().child(fewer), cx)])
            .collect()
    }

    fn in_the_way_row(&self, cx: &Context<Self>) -> Option<AnyElement> {
        let told = self.in_the_way(cx)?;
        let explained = mend::explained(&told, cx);
        let command = mend::command(&told, self.cockpit.read(cx).readiness(), cx)
            .map(|command| command.pt(space::S2));
        let act = mend::act(ids::NEW_SESSION_MEND, &told, &self.cockpit, cx)
            .map(|act| act.commit(false, cx).track_focus(&self.mend_focus));
        let other = mend::other_way(ids::NEW_SESSION_CONSOLE, &told, &self.cockpit, cx);
        let acts = act.map(|act| {
            h_flex()
                .pt(space::S3)
                .gap(space::S2)
                .child(act)
                .children(other)
        });
        Some(
            v_flex()
                .id(ids::NEW_SESSION_IN_THE_WAY)
                .w_full()
                .pt(space::S2)
                .child(labelled("", explained.children(acts).children(command), cx))
                .test_support()
                .into_any_element(),
        )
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
        let copy = (place == Place::Worktree).then(|| hint(A_COPY, cx));
        let tabs = v_flex()
            .w_full()
            .child(h_flex().w_full().child(self.place_field(place, cx)))
            .children(copy);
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
        let mends = self.in_the_way(cx).is_some_and(|told| told.step.is_some());
        let label = match (self.waiting, mends) {
            (true, _) => "Preparing…",
            (false, true) if self.can_start(cx) => "Start anyway",
            (false, _) => "Start",
        };
        let start = Button::new(ids::NEW_SESSION_START)
            .label(label)
            .map(|start| match mends && self.can_start(cx) {
                true => start.offered(cx.theme().foreground, cx),
                false => start.commit(!self.can_start(cx), cx),
            })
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
            .children(self.choice_rows(cx))
            .children(self.in_the_way_row(cx))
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
