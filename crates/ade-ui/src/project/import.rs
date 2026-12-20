use std::path::PathBuf;

use ade_core::ProjectId;
use ade_project::{Document, Draft, KitKind, plain_name};
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::checkbox::Checkbox;
use gpui_kit::component::input::Input;
use gpui_kit::component::{ActiveTheme, Disableable, Sizable, StyledExt, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, Context, PathPromptOptions, SharedString, TestSupportExt, Window, div};

use super::kit::{DraftRow, Mode};
use super::{ProjectView, field, input, written};
use crate::cockpit::CenterView;
use crate::format::counted;
use crate::ids;
use crate::tokens::{Type, space, width};
use crate::widgets::mono;

const NAME_RULE: &str = "use lowercase letters, digits and dashes.";
const NOTHING_FOUND: &str = "That folder has no prompt files: .md, .markdown, .txt or .prompt.";

fn file_name(draft: &Draft) -> String {
    draft
        .source
        .file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_default()
}

impl ProjectView {
    pub fn pick_prompts(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let chosen = cx.prompt_for_paths(PathPromptOptions {
            files: false,
            directories: true,
            multiple: false,
            prompt: Some("Import prompts".into()),
        });
        let view = cx.weak_entity();
        self.kit.loading = Some(window.spawn(cx, async move |cx| {
            let Ok(Ok(Some(paths))) = chosen.await else {
                return;
            };
            let Some(folder) = paths.into_iter().next() else {
                return;
            };
            cx.update(|window, cx| {
                view.update(cx, |this, cx| this.import_prompts(folder, window, cx))
                    .ok();
            })
            .ok();
        }));
    }

    pub fn import_prompts(&mut self, folder: PathBuf, window: &mut Window, cx: &mut Context<Self>) {
        let CenterView::Project(project) = self.cockpit.read(cx).view() else {
            return;
        };
        let read = self
            .cockpit
            .update(cx, |cockpit, cx| cockpit.prompt_drafts(project, folder, cx));
        let view = cx.weak_entity();
        self.kit.loading = Some(window.spawn(cx, async move |cx| {
            let read = read.await;
            cx.update(|window, cx| {
                view.update(cx, |this, cx| this.show_drafts(read, window, cx))
                    .ok();
            })
            .ok();
        }));
    }

    fn show_drafts(
        &mut self,
        read: Result<Vec<Draft>, String>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match read {
            Ok(drafts) if drafts.is_empty() => self.kit.note = Some(NOTHING_FOUND.to_owned()),
            Ok(drafts) => {
                let rows = drafts
                    .into_iter()
                    .map(|draft| {
                        let description = field("When Claude Code should use it", window, cx);
                        let text = draft.document.description.clone();
                        description.update(cx, |state, cx| state.set_value(text, window, cx));
                        let name = field("skill-name", window, cx);
                        let text = draft.document.name.clone();
                        name.update(cx, |state, cx| state.set_value(text, window, cx));
                        DraftRow {
                            draft,
                            include: true,
                            name,
                            description,
                        }
                    })
                    .collect();
                self.kit.mode = Mode::Import(rows);
                self.kit.note = None;
            }
            Err(problem) => self.kit.note = Some(problem),
        }
        cx.notify();
    }

    pub fn include_draft(&mut self, source: &str, include: bool, cx: &mut Context<Self>) {
        if let Mode::Import(rows) = &mut self.kit.mode
            && let Some(row) = rows.iter_mut().find(|row| file_name(&row.draft) == source)
        {
            row.include = include;
            cx.notify();
        }
    }

    pub fn save_import(&mut self, project: ProjectId, cx: &mut Context<Self>) {
        let Mode::Import(rows) = &self.kit.mode else {
            return;
        };
        let documents: Vec<Document> = rows
            .iter()
            .filter(|row| row.include)
            .map(|row| Document {
                name: written(&row.name, cx),
                description: written(&row.description, cx),
                ..row.draft.document.clone()
            })
            .collect();
        let known = self.cockpit.read(cx).setup(project);
        let problem = documents.iter().enumerate().find_map(|(at, document)| {
            let name = &document.name;
            if !plain_name(name) {
                Some(format!("{name:?} cannot be a skill name: {NAME_RULE}"))
            } else if document.description.is_empty() {
                Some(format!("The skill {name} needs a one-line description."))
            } else if documents[..at].iter().any(|other| &other.name == name) {
                Some(format!("Two of the chosen prompts are named {name}."))
            } else if known.is_some_and(|setup| setup.in_project(KitKind::Skill, name)) {
                Some(format!("This project already has the skill {name}."))
            } else {
                None
            }
        });
        if problem.is_some() {
            self.kit.note = problem;
            cx.notify();
            return;
        }
        if !documents.is_empty() {
            self.cockpit.update(cx, |cockpit, cx| {
                cockpit.save_kit_items(project, KitKind::Skill, documents, None, false, cx);
            });
        }
        self.close_kit_form(cx);
    }
}

fn draft_row(row: &DraftRow, cx: &Context<ProjectView>) -> impl IntoElement {
    let theme = cx.theme();
    let source = file_name(&row.draft);
    let toggled = source.clone();
    v_flex()
        .id(ids::import_row(&source))
        .w_full()
        .py(space::S2)
        .gap(space::S1)
        .border_b_1()
        .border_color(theme.border)
        .child(
            h_flex()
                .gap(space::S3)
                .child(
                    Checkbox::new(ids::import_include(&source))
                        .checked(row.include)
                        .on_click(cx.listener(move |this, include: &bool, _, cx| {
                            this.include_draft(&toggled, *include, cx);
                        })),
                )
                .child(
                    div()
                        .id(ids::import_name(&source))
                        .flex_none()
                        .w(width::NAME)
                        .child(Input::new(&row.name).small())
                        .test_support(),
                )
                .child(
                    mono(source.clone(), cx)
                        .min_w_0()
                        .truncate()
                        .text_color(theme.muted_foreground),
                ),
        )
        .child(input(ids::import_description(&source), &row.description))
        .test_support()
}

pub(super) fn import(
    project: ProjectId,
    rows: &[DraftRow],
    cx: &Context<ProjectView>,
) -> AnyElement {
    let theme = cx.theme();
    let chosen = rows.iter().filter(|row| row.include).count();
    v_flex()
        .w_full()
        .gap(space::S4)
        .child(
            v_flex()
                .gap(space::S1)
                .child(div().font_medium().child("Import prompts as skills"))
                .child(
                    div()
                        .type_meta()
                        .text_color(theme.muted_foreground)
                        .child("Each file becomes a skill. Check the one-line descriptions: Claude Code picks a skill by them."),
                ),
        )
        .child(v_flex().w_full().children(rows.iter().map(|row| draft_row(row, cx))))
        .child(
            h_flex()
                .gap(space::S2)
                .child(
                    Button::new(ids::IMPORT_SAVE)
                        .primary()
                        .small()
                        .label(SharedString::from(format!(
                            "Import {}",
                            counted(chosen, "skill")
                        )))
                        .disabled(chosen == 0)
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.save_import(project, cx);
                        })),
                )
                .child(
                    Button::new(ids::IMPORT_CANCEL)
                        .ghost()
                        .small()
                        .label("Cancel")
                        .on_click(cx.listener(|this, _, _, cx| this.close_kit_form(cx))),
                ),
        )
        .into_any_element()
}
