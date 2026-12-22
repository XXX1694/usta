use ade_core::{AgentKind, Project};
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::checkbox::Checkbox;
use gpui_kit::component::input::Input;
use gpui_kit::component::{ActiveTheme, Sizable, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, Context, Div, SharedString, TestSupportExt, Window, div};

use super::fields::field;
use super::{NewSessionForm, Place};
use crate::format::home_path;
use crate::ids;
use crate::terminals::agent_program;
use crate::tokens::{Type, space};
use crate::widgets::{Idle as _, mono};

fn group(rows: impl IntoIterator<Item = Div>) -> Div {
    v_flex().w_full().gap(space::S2).children(rows)
}

impl NewSessionForm {
    fn chosen(&self, cx: &App) -> Option<Project> {
        let view = self.cockpit.read(cx);
        self.project
            .and_then(|id| view.state().project(id))
            .map(|project| Project::clone(project))
    }

    fn note(&self, chosen: Option<&Project>, place: Place, cx: &App) -> Option<String> {
        if let (true, Some(program)) = (self.agent_missing(cx), agent_program(self.choices.agent)) {
            return Some(format!("{program} was not found in your login shell"));
        }
        let project = chosen?;
        Some(match place {
            Place::Folder => format!("Runs in {}", home_path(&project.root)),
            Place::Worktree => {
                let base = self
                    .cockpit
                    .read(cx)
                    .worktrees(project.id)
                    .and_then(|known| known.base.clone())
                    .unwrap_or_else(|| "the current branch".to_owned());
                format!("Runs in its own copy, branched from {base}")
            }
        })
    }

    fn problem(&self, cx: &App) -> Option<String> {
        self.cockpit
            .read(cx)
            .slot_problem(self.project?)
            .map(str::to_owned)
    }

    fn worktree_fields(&self, cx: &Context<Self>) -> Vec<Div> {
        let theme = cx.theme();
        let branch = field(
            "Branch",
            div()
                .id(ids::NEW_SESSION_BRANCH)
                .w_full()
                .font_family(theme.mono_font_family.clone())
                .child(Input::new(&self.branch))
                .test_support(),
            cx,
        );
        let setup = self.setup_command(cx).map(|command| {
            let tick = Checkbox::new(ids::NEW_SESSION_SETUP)
                .small()
                .flex_none()
                .label("Run first")
                .checked(self.setup)
                .on_click(cx.listener(|form, checked: &bool, _, cx| {
                    form.set_setup(*checked, cx);
                }));
            let command = mono(SharedString::from(command), cx)
                .flex_1()
                .min_w_0()
                .truncate()
                .text_color(theme.muted_foreground);
            field(
                "Setup",
                h_flex().w_full().gap(space::S3).child(tick).child(command),
                cx,
            )
        });
        [branch].into_iter().chain(setup).collect()
    }

    fn place_rows(&self, place: Place, cx: &Context<Self>) -> Option<Div> {
        self.offers_worktree(cx).then(|| {
            let below = (place == Place::Worktree).then(|| self.worktree_fields(cx));
            group([field("Runs in", self.place_field(place, cx), cx)])
                .children(below.into_iter().flatten())
        })
    }

    fn claude_rows(&self, cx: &Context<Self>) -> Option<Div> {
        (self.choices.agent == AgentKind::Claude).then(|| {
            group([
                field("Model", self.thinking_field(cx), cx),
                field("Permissions", self.mode_field(cx), cx),
            ])
        })
    }

    fn orchestrator_row(&self, cx: &Context<Self>) -> Option<Div> {
        (self.choices.agent == AgentKind::Claude).then(|| {
            field("Orchestrator", self.orchestrator_field(cx), cx)
                .pt(space::S4)
                .border_t_1()
                .border_color(cx.theme().border)
        })
    }

    fn footer(&self, note: Option<String>, cx: &Context<Self>) -> impl IntoElement {
        let start = if self.waiting {
            "Preparing…"
        } else {
            "Start"
        };
        h_flex()
            .w_full()
            .pt(space::S2)
            .gap(space::S2)
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .truncate()
                    .type_meta()
                    .text_color(cx.theme().muted_foreground)
                    .children(note.map(SharedString::from)),
            )
            .child(
                Button::new(ids::NEW_SESSION_CANCEL)
                    .ghost()
                    .label("Cancel")
                    .track_focus(&self.cancel_focus)
                    .idle(cx, self.waiting)
                    .on_click(cx.listener(|form, _, window, cx| form.cancel(window, cx))),
            )
            .child(
                Button::new(ids::NEW_SESSION_START)
                    .primary()
                    .label(start)
                    .track_focus(&self.start_focus)
                    .idle_solid(cx, !self.can_start(cx))
                    .on_click(cx.listener(|form, _, window, cx| form.start(window, cx))),
            )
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
        let note = self.note(chosen.as_ref(), place, cx);
        let problem = self.problem(cx).filter(|_| place == Place::Worktree);
        v_flex()
            .id(ids::NEW_SESSION_FORM)
            .w_full()
            .pt(space::S2)
            .gap(space::S4)
            .child(group([
                field("Project", self.project_field(chosen.as_ref(), cx), cx),
                field("Agent", self.agent_field(cx), cx),
            ]))
            .children(self.claude_rows(cx))
            .children(self.place_rows(place, cx))
            .children(self.orchestrator_row(cx))
            .children(problem.map(|problem| self.problem_line(problem, cx)))
            .child(self.footer(note, cx))
            .test_support()
    }
}
