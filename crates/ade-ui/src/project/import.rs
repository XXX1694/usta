use std::path::PathBuf;

use ade_core::ProjectId;
use ade_project::{Document, Draft, KitKind, plain_name};
use gpui_kit::component::button::Button;
use gpui_kit::component::checkbox::Checkbox;
use gpui_kit::component::{ActiveTheme, Sizable as _, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, Context, PathPromptOptions, SharedString, TestSupportExt, Window, div};

use super::kit::{DraftRow, Mode};
use super::{ProjectView, field, written};
use crate::cockpit::CenterView;
use crate::folio::{blank, measure, parted};
use crate::format::counted;
use crate::ids;
use crate::page::{self, Leaf};
use crate::tokens::{Type, leaf as paper, press, space};
use crate::words::Words as _;

const TITLE: &str = "Import prompts as skills";
const ABOUT: &str = "Each file becomes a skill. Claude Code picks a skill by its one-line description, so check them.";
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
        self.forms.kit.loading = Some(window.spawn(cx, async move |cx| {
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
        self.forms.kit.loading = Some(window.spawn(cx, async move |cx| {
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
            Ok(drafts) if drafts.is_empty() => self.forms.kit.note = Some(NOTHING_FOUND.to_owned()),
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
                self.forms.kit.show(Mode::Import(rows));
                self.forms.kit.keep = false;
            }
            Err(problem) => self.forms.kit.note = Some(problem),
        }
        cx.notify();
    }

    pub fn include_draft(&mut self, source: &str, include: bool, cx: &mut Context<Self>) {
        if let Mode::Import(rows) = &mut self.forms.kit.mode
            && let Some(row) = rows.iter_mut().find(|row| file_name(&row.draft) == source)
        {
            row.include = include;
            cx.notify();
        }
    }

    pub fn save_import(&mut self, project: ProjectId, cx: &mut Context<Self>) {
        let Mode::Import(rows) = &self.forms.kit.mode else {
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
            self.forms.kit.note = problem;
            cx.notify();
            return;
        }
        if documents.is_empty() {
            self.close_kit_form(cx);
            return;
        }
        self.forms.kit.note = None;
        self.write_kit_items(project, KitKind::Skill, documents, None, cx);
    }
}

fn draft_row(row: &DraftRow, leaf: Leaf, cx: &Context<ProjectView>) -> impl IntoElement + use<> {
    let source = file_name(&row.draft);
    let toggled = source.clone();
    let quiet = cx.theme().muted_foreground;
    let tick = h_flex().h(measure::FIELD).max_w_full().child(
        Checkbox::new(ids::import_include(&source))
            .small()
            .accessibility_label(source.clone())
            .checked(row.include)
            .child(
                div()
                    .min_w_0()
                    .truncate()
                    .type_note()
                    .text_color(quiet)
                    .child(SharedString::from(source.clone())),
            )
            .on_click(cx.listener(move |this, include: &bool, _, cx| {
                this.include_draft(&toggled, *include, cx);
            })),
    );
    let (beside, over) = if leaf.annotated() {
        (Some(tick), None)
    } else {
        (None, Some(tick))
    };
    let body = v_flex()
        .w_full()
        .gap(space::S1)
        .children(over)
        .child(
            div()
                .w(measure::NAME)
                .child(blank(ids::import_name(&source), &row.name).named("Name")),
        )
        .child(blank(ids::import_description(&source), &row.description).named("Description"));
    leaf.row(beside, body)
        .id(ids::import_row(&source))
        .pt(space::S6)
        .test_support()
}

pub(super) fn import(
    project: ProjectId,
    rows: &[DraftRow],
    leaf: Leaf,
    cx: &Context<ProjectView>,
) -> AnyElement {
    let chosen = rows.iter().filter(|row| row.include).count();
    let save = Button::new(ids::IMPORT_SAVE)
        .label(SharedString::from(format!(
            "Import {}",
            counted(chosen, "skill")
        )))
        .commit(chosen == 0, cx)
        .on_click(cx.listener(move |this, _, _, cx| {
            this.save_import(project, cx);
        }));
    let cancel = Button::new(ids::IMPORT_CANCEL)
        .label("Cancel")
        .word(cx.theme().foreground, cx)
        .mr(-press::PAD)
        .on_click(cx.listener(|this, _, _, cx| this.close_kit_form(cx)));
    let head = v_flex()
        .w_full()
        .gap(space::S1)
        .child(div().type_title().child(TITLE))
        .child(page::hint(ABOUT, cx));
    v_flex()
        .w_full()
        .child(leaf.row(None, head).pt(paper::SECTION))
        .children(rows.iter().map(|row| draft_row(row, leaf, cx)))
        .child(
            leaf.row(None, parted(save, Some(cancel.into_any_element())))
                .pt(space::S6),
        )
        .into_any_element()
}
