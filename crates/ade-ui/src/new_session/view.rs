use ade_core::{AgentKind, Project};
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::checkbox::Checkbox;
use gpui_kit::component::input::Input;
use gpui_kit::component::tab::{Tab, TabBar};
use gpui_kit::component::{ActiveTheme, Sizable, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, Context, SharedString, TestSupportExt, Window, div};

use super::fields::field;
use super::{NewSessionForm, Place};
use crate::ids;
use crate::terminals::agent_program;
use crate::tokens::{Type, space};
use crate::widgets::{Idle as _, mono};

impl NewSessionForm {
    fn chosen(&self, cx: &App) -> Option<Project> {
        let view = self.cockpit.read(cx);
        self.project
            .and_then(|id| view.state().project(id))
            .map(|project| Project::clone(project))
    }

    fn note(&self, chosen: Option<&Project>, place: Place, cx: &App) -> Option<String> {
        if let (true, Some(program)) = (self.agent_missing(cx), agent_program(self.choices.agent)) {
            return Some(format!("{program} was not found in your login shell."));
        }
        let project = chosen?;
        Some(match place {
            Place::Folder => format!("Runs in {}", project.root.display()),
            Place::Worktree => {
                let base = self
                    .cockpit
                    .read(cx)
                    .worktrees(project.id)
                    .and_then(|known| known.base.clone())
                    .unwrap_or_else(|| "the current branch".to_owned());
                format!("Runs in its own copy of the repository, branched from {base}")
            }
        })
    }

    fn problem(&self, cx: &App) -> Option<String> {
        self.cockpit
            .read(cx)
            .slot_problem(self.project?)
            .map(str::to_owned)
    }

    fn place_field(&self, place: Place, cx: &Context<Self>) -> impl IntoElement {
        div()
            .id(ids::NEW_SESSION_PLACE)
            .child(
                TabBar::new(ids::NEW_SESSION_PLACE_TABS)
                    .segmented()
                    .selected_index(usize::from(place == Place::Worktree))
                    .on_click(cx.listener(|form, index: &usize, _, cx| {
                        let place = if *index == 1 {
                            Place::Worktree
                        } else {
                            Place::Folder
                        };
                        form.set_place(place, cx);
                    }))
                    .child(Tab::new().label("Project folder"))
                    .child(Tab::new().label("New worktree")),
            )
            .test_support()
    }

    fn claude_fields(&self, cx: &Context<Self>) -> Vec<AnyElement> {
        if self.choices.agent != AgentKind::Claude {
            return Vec::new();
        }
        vec![
            field("Permissions", self.mode_field(cx), cx).into_any_element(),
            field("Model", self.model_field(cx), cx).into_any_element(),
            field("Effort", self.effort_field(cx), cx).into_any_element(),
            field("Orchestrator", self.orchestrator_field(cx), cx).into_any_element(),
        ]
    }

    fn worktree_fields(&self, cx: &Context<Self>) -> Vec<AnyElement> {
        let theme = cx.theme();
        let branch = field(
            "Branch",
            div()
                .id(ids::NEW_SESSION_BRANCH)
                .flex_1()
                .font_family(theme.mono_font_family.clone())
                .child(Input::new(&self.branch))
                .test_support(),
            cx,
        );
        let setup = self.setup_command(cx).map(|command| {
            let tick = Checkbox::new(ids::NEW_SESSION_SETUP)
                .small()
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
            let control = h_flex()
                .flex_1()
                .min_w_0()
                .gap(space::S2)
                .child(tick)
                .child(command);
            field("Setup", control, cx).into_any_element()
        });
        [branch.into_any_element()]
            .into_iter()
            .chain(setup)
            .collect()
    }

    fn buttons(&self, cx: &Context<Self>) -> impl IntoElement {
        let start = if self.waiting {
            "Preparing…"
        } else {
            "Start"
        };
        h_flex()
            .pt(space::S4)
            .justify_end()
            .gap(space::S2)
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
}

impl Render for NewSessionForm {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme();
        let chosen = self.chosen(cx);
        let place = self.place(cx);
        let in_worktree = place == Place::Worktree;
        let note = self.note(chosen.as_ref(), place, cx);
        let problem = self.problem(cx).filter(|_| in_worktree);
        v_flex()
            .id(ids::NEW_SESSION_FORM)
            .w_full()
            .gap(space::S1)
            .child(field(
                "Project",
                self.project_field(chosen.as_ref(), cx),
                cx,
            ))
            .child(field("Agent", self.agent_field(cx), cx))
            .children(self.claude_fields(cx))
            .when(self.offers_worktree(cx), |form| {
                form.child(field("Runs in", self.place_field(place, cx), cx))
            })
            .when(in_worktree, |form| form.children(self.worktree_fields(cx)))
            .children(note.map(|note| {
                div()
                    .pt(space::S2)
                    .w_full()
                    .type_meta()
                    .text_color(theme.muted_foreground)
                    .child(SharedString::from(note))
            }))
            .children(problem.map(|problem| {
                div()
                    .id(ids::NEW_SESSION_PROBLEM)
                    .pt(space::S1)
                    .w_full()
                    .type_meta()
                    .text_color(theme.danger)
                    .child(SharedString::from(problem))
                    .test_support()
            }))
            .child(self.buttons(cx))
            .test_support()
    }
}
