use ade_core::ProjectId;
use ade_project::Run;
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::input::InputState;
use gpui_kit::component::{ActiveTheme, Disableable, Sizable, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, Context, Entity, SharedString, Window, div};

use super::{ProjectView, field, input, labeled, written};
use crate::cockpit::ProjectSetup;
use crate::ids;
use crate::widgets::mono;

const SETUP_HINT: &str =
    "Prepares a fresh copy of the project: install dependencies, generate code.";
const DEV_HINT: &str = "Starts the app. The Run button of a session uses it.";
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
            .gap_2()
            .text_sm()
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
            .gap_1p5()
            .child(labeled(label, hint, input(id, state), cx))
            .children(suggested(id, state, suggestion, cx))
    };
    v_flex()
        .w_full()
        .gap_5()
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
            h_flex().gap_3().child(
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
                .text_sm()
                .text_color(cx.theme().muted_foreground)
                .child(SharedString::from(format!(
                    "Kept in {} inside the project.",
                    ade_project::CONFIG_FILE
                ))),
        )
        .into_any_element()
}
