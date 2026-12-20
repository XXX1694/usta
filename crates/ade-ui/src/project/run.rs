use ade_core::ProjectId;
use ade_project::Run;
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::input::InputState;
use gpui_kit::component::{ActiveTheme, Disableable, Sizable, StyledExt, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, Context, Entity, SharedString, TestSupportExt, Window, div};

use super::{ProjectView, command_input, field, labeled, written};
use crate::cockpit::ProjectSetup;
use crate::ids;
use crate::tokens::{Type, space, width};
use crate::widgets::{dot, mono};

const SETUP_HINT: &str =
    "Prepares a fresh copy of the project: install dependencies, generate code.";
const DEV_HINT: &str = "Starts the app. The Run button of a session uses it.";
const WAITING: &str = "Waiting for your approval";
const WAITING_NOTE: &str = "These commands came with the project or changed outside Usta. Nothing runs them until you approve exactly this text.";
const PREVIEW_HINT: &str = "Where the running app answers, such as http://localhost:3000.";

pub(super) struct RunFields {
    setup: Entity<InputState>,
    dev: Entity<InputState>,
    preview: Entity<InputState>,
    filled: Option<(ProjectId, Run)>,
}

impl RunFields {
    pub(super) fn new(window: &mut Window, cx: &mut Context<ProjectView>) -> Self {
        Self {
            setup: field("No setup command", window, cx),
            dev: field("No dev command", window, cx),
            preview: field("No preview address", window, cx),
            filled: None,
        }
    }

    pub(super) fn sync(
        &mut self,
        project: ProjectId,
        saved: &Run,
        window: &mut Window,
        cx: &mut Context<ProjectView>,
    ) {
        if self
            .filled
            .as_ref()
            .is_some_and(|(known, run)| *known == project && run == saved)
        {
            return;
        }
        self.filled = Some((project, saved.clone()));
        for (state, value) in [
            (&self.setup, &saved.setup),
            (&self.dev, &saved.dev),
            (&self.preview, &saved.preview),
        ] {
            let text = value.clone().unwrap_or_default();
            state.update(cx, |state, cx| state.set_value(text, window, cx));
        }
    }

    fn written(&self, cx: &App) -> Run {
        let read =
            |state: &Entity<InputState>| Some(written(state, cx)).filter(|text| !text.is_empty());
        Run {
            setup: read(&self.setup),
            dev: read(&self.dev),
            preview: read(&self.preview),
        }
    }
}

impl ProjectView {
    pub fn save_run(&mut self, project: ProjectId, cx: &mut Context<Self>) {
        let run = self.run.written(cx);
        self.cockpit
            .update(cx, |cockpit, cx| cockpit.save_run(project, run, cx));
    }

    pub fn approve_run(&mut self, project: ProjectId, cx: &mut Context<Self>) {
        let Some(seen) = self
            .cockpit
            .read(cx)
            .setup(project)
            .map(|setup| setup.config.run.clone())
        else {
            return;
        };
        self.cockpit
            .update(cx, |cockpit, cx| cockpit.approve_run(project, seen, cx));
    }
}

fn waiting(project: ProjectId, run: &Run, cx: &Context<ProjectView>) -> AnyElement {
    let theme = cx.theme();
    let line = |label: &'static str, command: &str| {
        h_flex()
            .items_start()
            .gap(space::S3)
            .child(div().flex_none().w(width::TAG).font_medium().child(label))
            .child(
                mono(command.to_owned(), cx)
                    .flex_1()
                    .min_w_0()
                    .text_color(theme.muted_foreground),
            )
    };
    v_flex()
        .id(ids::RUN_WAITING)
        .w_full()
        .gap(space::S2)
        .pb(space::S4)
        .border_b_1()
        .border_color(theme.border)
        .child(
            h_flex()
                .gap(space::S2)
                .child(dot(theme.warning))
                .child(div().flex_1().font_medium().child(WAITING))
                .child(
                    Button::new(ids::RUN_APPROVE)
                        .primary()
                        .small()
                        .label("Approve")
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.approve_run(project, cx);
                        })),
                ),
        )
        .child(
            div()
                .type_meta()
                .text_color(theme.muted_foreground)
                .child(WAITING_NOTE),
        )
        .children(run.setup.as_deref().map(|command| line("Setup", command)))
        .children(run.dev.as_deref().map(|command| line("Dev", command)))
        .test_support()
        .into_any_element()
}

fn suggested(
    key: &'static str,
    state: &Entity<InputState>,
    suggestion: Option<&str>,
    cx: &Context<ProjectView>,
) -> Option<AnyElement> {
    let suggestion = suggestion.filter(|_| written(state, cx).is_empty())?;
    let (state, text) = (state.clone(), suggestion.to_owned());
    Some(
        h_flex()
            .gap(space::S2)
            .type_meta()
            .text_color(cx.theme().muted_foreground)
            .child("Suggested")
            .child(mono(suggestion.to_owned(), cx).min_w_0().truncate())
            .child(
                Button::new(ids::suggestion_use(key))
                    .ghost()
                    .xsmall()
                    .label("Use")
                    .on_click(cx.listener(move |_, _, window, cx| {
                        let text = text.clone();
                        state.update(cx, |state, cx| state.set_value(text, window, cx));
                        cx.notify();
                    })),
            )
            .into_any_element(),
    )
}

pub(super) fn run_tab(
    view: &ProjectView,
    project: ProjectId,
    setup: &ProjectSetup,
    cx: &Context<ProjectView>,
) -> AnyElement {
    let fields = &view.run;
    let unchanged = fields.written(cx) == setup.config.run;
    let hints = &setup.suggestion.run;
    let row = |id: &'static str,
               label: &'static str,
               hint: &'static str,
               state: &Entity<InputState>,
               suggestion: Option<&str>| {
        v_flex()
            .gap(space::S1)
            .child(labeled(label, hint, command_input(id, state, cx), cx))
            .children(suggested(id, state, suggestion, cx))
    };
    v_flex()
        .w_full()
        .gap(space::S5)
        .when(!setup.run_reviewed(), |body| {
            body.child(waiting(project, &setup.config.run, cx))
        })
        .child(row(
            ids::RUN_SETUP,
            "Setup",
            SETUP_HINT,
            &fields.setup,
            hints.setup.as_deref(),
        ))
        .child(row(
            ids::RUN_DEV,
            "Dev command",
            DEV_HINT,
            &fields.dev,
            hints.dev.as_deref(),
        ))
        .child(row(
            ids::RUN_PREVIEW,
            "Preview address",
            PREVIEW_HINT,
            &fields.preview,
            hints.preview.as_deref(),
        ))
        .child(
            h_flex().gap(space::S3).child(
                Button::new(ids::RUN_SAVE)
                    .primary()
                    .small()
                    .label("Save")
                    .disabled(unchanged)
                    .on_click(cx.listener(move |this, _, _, cx| this.save_run(project, cx))),
            ),
        )
        .child(
            div()
                .type_meta()
                .text_color(cx.theme().muted_foreground)
                .child(SharedString::from(format!(
                    "Kept in {} inside the project.",
                    ade_project::CONFIG_FILE
                ))),
        )
        .into_any_element()
}
