use ade_core::ProjectId;
use ade_project::Run;
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::input::InputState;
use gpui_kit::component::{ActiveTheme, StyledExt, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, Context, Entity, SharedString, TestSupportExt, Window, div};

use super::{ProjectView, command_input, field, form_end, form_row, labeled, written};
use crate::cockpit::ProjectSetup;
use crate::ids;
use crate::page;
use crate::surface::Card as _;
use crate::tokens::{Type, space, width};
use crate::widgets::{Idle as _, mono};

const SETUP_HINT: &str = "Installs dependencies, generates code";
const DEV_HINT: &str = "Starts the app. Run uses it";
const WAITING: &str = "Approve the commands of this project";
const WAITING_NOTE: &str = "These commands came with the project or changed outside Usta. Nothing runs them until you approve exactly this text.";
const PREVIEW_HINT: &str = "Where the running app answers: http://localhost:3000";

pub(super) struct RunFields {
    setup: Entity<InputState>,
    dev: Entity<InputState>,
    preview: Entity<InputState>,
    filled: Option<Run>,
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

    pub(super) fn sync(&mut self, saved: &Run, window: &mut Window, cx: &mut Context<ProjectView>) {
        if self.filled.as_ref() == Some(saved) {
            return;
        }
        let before = self.filled.replace(saved.clone()).unwrap_or_default();
        for (state, known, value) in [
            (&self.setup, before.setup, &saved.setup),
            (&self.dev, before.dev, &saved.dev),
            (&self.preview, before.preview, &saved.preview),
        ] {
            if written(state, cx) == known.unwrap_or_default() {
                let text = value.clone().unwrap_or_default();
                state.update(cx, |state, cx| state.set_value(text, window, cx));
            }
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
        let run = self.forms.run.written(cx);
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
            .child(
                div()
                    .flex_none()
                    .w(width::TAG)
                    .text_color(theme.muted_foreground)
                    .child(label),
            )
            .child(mono(command.to_owned(), cx).flex_1().min_w_0())
    };
    v_flex()
        .id(ids::RUN_WAITING)
        .w_full()
        .waiting_card(true, cx)
        .gap(space::S2)
        .child(div().font_medium().child(WAITING))
        .child(
            div()
                .type_meta()
                .text_color(theme.muted_foreground)
                .child(WAITING_NOTE),
        )
        .children(run.setup.as_deref().map(|command| line("Setup", command)))
        .children(run.dev.as_deref().map(|command| line("Dev", command)))
        .child(
            h_flex().justify_end().child(
                Button::new(ids::RUN_APPROVE)
                    .primary()
                    .label("Approve")
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.approve_run(project, cx);
                    })),
            ),
        )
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
            .w_full()
            .gap(space::S2)
            .type_caption()
            .text_color(cx.theme().muted_foreground)
            .child("Suggested")
            .child(
                mono(suggestion.to_owned(), cx)
                    .flex_1()
                    .min_w_0()
                    .truncate(),
            )
            .child(
                Button::new(ids::suggestion_use(key))
                    .ghost()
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
    let fields = &view.forms.run;
    let unchanged = fields.written(cx) == setup.config.run;
    let hints = &setup.suggestion.run;
    let row = |id: &'static str,
               label: &'static str,
               hint: &'static str,
               state: &Entity<InputState>,
               suggestion: Option<&str>| {
        let control = v_flex()
            .w_full()
            .gap(space::S1)
            .child(command_input(id, state, cx))
            .children(suggested(id, state, suggestion, cx));
        form_row(ids::setting(label), labeled(label, hint, control, cx))
    };
    let kept = div()
        .type_meta()
        .text_color(cx.theme().muted_foreground)
        .child(SharedString::from(format!(
            "Kept in {} inside the project",
            ade_project::CONFIG_FILE
        )));
    let save = Button::new(ids::RUN_SAVE)
        .primary()
        .label("Save")
        .idle_solid(cx, unchanged)
        .on_click(cx.listener(move |this, _, _, cx| this.save_run(project, cx)));
    v_flex()
        .w_full()
        .gap(space::S8)
        .when(!setup.run_reviewed(), |body| {
            body.child(waiting(project, &setup.config.run, cx))
        })
        .child(
            page::block(
                "Commands",
                [
                    row(
                        ids::RUN_SETUP,
                        "Setup",
                        SETUP_HINT,
                        &fields.setup,
                        hints.setup.as_deref(),
                    ),
                    row(
                        ids::RUN_DEV,
                        "Dev command",
                        DEV_HINT,
                        &fields.dev,
                        hints.dev.as_deref(),
                    ),
                    row(
                        ids::RUN_PREVIEW,
                        "Preview address",
                        PREVIEW_HINT,
                        &fields.preview,
                        hints.preview.as_deref(),
                    ),
                ],
                cx,
            )
            .child(form_end(kept.into_any_element(), save).pt(space::S2)),
        )
        .into_any_element()
}
