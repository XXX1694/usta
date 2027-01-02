use ade_core::ProjectId;
use ade_core::asked::revealed;
use ade_project::Run;
use ade_words as say;
use gpui_kit::component::button::Button;
use gpui_kit::component::input::InputState;
use gpui_kit::component::{ActiveTheme, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, Context, Entity, TestSupportExt, Window, div};

use super::logs::logs;
use super::{ProjectView, field, written};
use crate::cockpit::ProjectSetup;
use crate::folio::{blank, slip};
use crate::ids;
use crate::page::{self, Leaf};
use crate::tokens::{Type, leaf as paper, press, size, space, width};
use crate::widgets::mono;
use crate::words::Words as _;

const SETUP_EXAMPLE: &str = "npm install";
const DEV_EXAMPLE: &str = "npm run dev";
const PREVIEW_EXAMPLE: &str = "http://localhost:3000";

pub(super) struct RunFields {
    setup: Entity<InputState>,
    dev: Entity<InputState>,
    preview: Entity<InputState>,
    filled: Option<Run>,
}

impl RunFields {
    pub(super) fn new(window: &mut Window, cx: &mut Context<ProjectView>) -> Self {
        Self {
            setup: field(|| SETUP_EXAMPLE, window, cx),
            dev: field(|| DEV_EXAMPLE, window, cx),
            preview: field(|| PREVIEW_EXAMPLE, window, cx),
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

    pub(super) fn edited(&self, saved: &Run, cx: &App) -> bool {
        self.written(cx) != *saved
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

fn waiting(project: ProjectId, run: &Run, leaf: Leaf, cx: &Context<ProjectView>) -> AnyElement {
    let quiet = cx.theme().muted_foreground;
    let line = |label: &'static str, command: &str| {
        let command = revealed(command).into_owned();
        h_flex()
            .items_start()
            .gap(space::S3)
            .child(
                div()
                    .flex_none()
                    .w(width::FIELD)
                    .type_code()
                    .text_color(quiet)
                    .child(label),
            )
            .child(
                mono(command.clone(), cx)
                    .id(ids::run_command(label))
                    .aria_label(command)
                    .flex_1()
                    .min_w_0()
                    .test_support(),
            )
    };
    let commands = v_flex()
        .gap(space::S1)
        .children(
            run.setup
                .as_deref()
                .map(|command| line(say::project::setup(), command)),
        )
        .children(
            run.dev
                .as_deref()
                .map(|command| line(say::project::dev(), command)),
        );
    let approve = Button::new(ids::RUN_APPROVE)
        .label(say::project::approve())
        .commit(false, cx)
        .on_click(cx.listener(move |this, _, _, cx| this.approve_run(project, cx)));
    let body = slip(cx)
        .id(ids::RUN_WAITING)
        .child(
            div()
                .type_title()
                .child(say::project::approve_these_commands()),
        )
        .child(commands)
        .child(page::hint(say::project::they_came_with_project_or(), cx))
        .child(h_flex().child(approve))
        .test_support();
    leaf.row(body).pt(paper::SECTION).into_any_element()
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
            .min_h(size::ROW_SM)
            .child(
                mono(suggestion.to_owned(), cx)
                    .min_w_0()
                    .truncate()
                    .text_color(cx.theme().muted_foreground),
            )
            .child(
                Button::new(ids::suggestion_use(key))
                    .label(say::project::to_use())
                    .accessibility_label(say::project::use_this(suggestion))
                    .word(cx.theme().foreground, cx)
                    .flex_none()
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
    leaf: Leaf,
    cx: &Context<ProjectView>,
) -> AnyElement {
    let fields = &view.forms.run;
    let hints = &setup.suggestion.run;
    let row = |id: &'static str,
               label: &'static str,
               state: &Entity<InputState>,
               suggestion: Option<&str>| {
        let line = blank(id, state).named(label).code();
        page::field(leaf, label, line, suggested(id, state, suggestion, cx), cx)
    };
    let is_saved = !fields.edited(&setup.config.run, cx);
    let save = Button::new(ids::RUN_SAVE)
        .label(say::common::save())
        .commit(is_saved, cx)
        .when(is_saved, |save| save.ml(-press::PAD))
        .tooltip(say::project::writes_the_file(ade_project::CONFIG_FILE))
        .on_click(cx.listener(move |this, _, _, cx| this.save_run(project, cx)));
    v_flex()
        .w_full()
        .when(!setup.run_reviewed(), |body| {
            body.child(waiting(project, &setup.config.run, leaf, cx))
        })
        .child(row(
            ids::RUN_SETUP,
            say::project::setup(),
            &fields.setup,
            hints.setup.as_deref(),
        ))
        .child(row(
            ids::RUN_DEV,
            say::project::dev(),
            &fields.dev,
            hints.dev.as_deref(),
        ))
        .child(row(
            ids::RUN_PREVIEW,
            say::project::preview_address(),
            &fields.preview,
            hints.preview.as_deref(),
        ))
        .child(leaf.row(h_flex().child(save)).pt(space::S6))
        .children(logs(view, project, leaf, cx))
        .into_any_element()
}
