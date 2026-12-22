use ade_core::ProjectId;
use ade_project::{Document, KitKind, plain_name, valid_name};
use gpui_kit::component::button::Button;
use gpui_kit::component::checkbox::Checkbox;
use gpui_kit::component::input::Textarea;
use gpui_kit::component::{ActiveTheme, Sizable, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, Context, TestSupportExt, Window, div};

use super::kit::{Mode, model_choice};
use super::{ProjectView, written};
use crate::fill;
use crate::folio::blank;
use crate::ids;
use crate::page::{self, Leaf};
use crate::tokens::{Type, leaf as paper, press, radius, space};
use crate::words::Words as _;

const NAME_HINT: &str = "Lowercase letters, digits and dashes. It names the file";
const DESCRIPTION_HINT: &str = "One line. Claude Code reads it to decide when to use this";
const BAD_NAME: &str = "The name takes lowercase letters, digits and dashes only.";
const NO_DESCRIPTION: &str = "Add a one-line description so Claude Code knows when to use it.";

impl ProjectView {
    fn fill_editor(&mut self, document: &Document, window: &mut Window, cx: &mut Context<Self>) {
        let fields = &self.forms.kit;
        let (name, description, body) = (
            document.name.clone(),
            document.description.clone(),
            document.body.clone(),
        );
        fields
            .name
            .update(cx, |state, cx| state.set_value(name, window, cx));
        fields
            .description
            .update(cx, |state, cx| state.set_value(description, window, cx));
        fields
            .body
            .update(cx, |state, cx| state.set_value(body, window, cx));
    }

    pub fn new_kit_item(&mut self, kind: KitKind, window: &mut Window, cx: &mut Context<Self>) {
        self.fill_editor(&Document::default(), window, cx);
        self.forms.kit.show(Mode::Edit {
            kind,
            original: None,
            extra: Vec::new(),
        });
        self.forms.kit.keep = false;
        cx.notify();
    }

    pub fn edit_kit_item(
        &mut self,
        project: ProjectId,
        kind: KitKind,
        name: String,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let listed = name.clone();
        let read = self.cockpit.update(cx, |cockpit, cx| {
            cockpit.read_kit_item(project, kind, name, false, cx)
        });
        let view = cx.weak_entity();
        self.forms.kit.loading = Some(window.spawn(cx, async move |cx| {
            let read = read.await;
            cx.update(|window, cx| {
                view.update(cx, |this, cx| {
                    match read {
                        Ok(document) => {
                            this.fill_editor(&document, window, cx);
                            this.forms.kit.show(Mode::Edit {
                                kind,
                                original: Some(listed.clone()),
                                extra: document.extra,
                            });
                            this.forms.kit.keep = false;
                        }
                        Err(problem) => this.forms.kit.note = Some(problem),
                    }
                    cx.notify();
                })
                .ok();
            })
            .ok();
        }));
    }

    pub fn close_kit_form(&mut self, cx: &mut Context<Self>) {
        self.forms.kit.show(Mode::List);
        cx.notify();
    }

    pub(super) fn write_kit_items(
        &mut self,
        project: ProjectId,
        kind: KitKind,
        documents: Vec<Document>,
        replaced: Option<String>,
        cx: &mut Context<Self>,
    ) {
        if std::mem::replace(&mut self.forms.kit.saving, true) {
            return;
        }
        let keep = self.forms.kit.keep;
        let saved = self.cockpit.update(cx, |cockpit, cx| {
            cockpit.save_kit_items(project, kind, documents, replaced, keep, cx)
        });
        cx.spawn(async move |this, cx| {
            let saved = saved.await.unwrap_or_default();
            this.update(cx, |this, cx| this.kit_items_written(project, saved, cx))
                .ok();
        })
        .detach();
    }

    fn kit_items_written(&mut self, project: ProjectId, saved: bool, cx: &mut Context<Self>) {
        let Some(forms) = self.forms_of(project).filter(|forms| forms.kit.saving) else {
            return;
        };
        if saved {
            forms.kit.show(Mode::List);
        } else {
            forms.kit.saving = false;
        }
        cx.notify();
    }

    pub fn set_keep_in_library(&mut self, keep: bool, cx: &mut Context<Self>) {
        self.forms.kit.keep = keep;
        cx.notify();
    }

    pub fn save_kit_item(&mut self, project: ProjectId, cx: &mut Context<Self>) {
        let Mode::Edit {
            kind,
            original,
            extra,
        } = &self.forms.kit.mode
        else {
            return;
        };
        let (kind, original, extra) = (*kind, original.clone(), extra.clone());
        let name = written(&self.forms.kit.name, cx);
        let description = written(&self.forms.kit.description, cx);
        let taken = original.as_deref() != Some(name.as_str())
            && self
                .cockpit
                .read(cx)
                .setup(project)
                .is_some_and(|setup| setup.in_project(kind, &name));
        let renamed = original.as_deref() != Some(name.as_str());
        let problem = if !valid_name(&name) || (renamed && !plain_name(&name)) {
            Some(BAD_NAME.to_owned())
        } else if description.is_empty() {
            Some(NO_DESCRIPTION.to_owned())
        } else if taken {
            Some(format!(
                "This project already has the {} {name}.",
                kind.label()
            ))
        } else {
            None
        };
        if problem.is_some() {
            self.forms.kit.note = problem;
            cx.notify();
            return;
        }
        let document = Document {
            name,
            description,
            extra,
            body: self.forms.kit.body.read(cx).value().to_string(),
        };
        self.forms.kit.note = None;
        self.write_kit_items(project, kind, vec![document], original, cx);
    }
}

pub(super) fn editor(
    view: &ProjectView,
    project: ProjectId,
    kind: KitKind,
    existing: bool,
    leaf: Leaf,
    cx: &Context<ProjectView>,
) -> AnyElement {
    let fields = &view.forms.kit;
    let name = written(&fields.name, cx);
    let in_library = view.cockpit.read(cx).setup(project).is_some_and(|setup| {
        setup
            .library
            .iter()
            .any(|item| item.kind == kind && item.name == name)
    });
    let title = if existing {
        format!("Edit the {}", kind.label())
    } else {
        format!("New {}", kind.label())
    };
    let keep = Checkbox::new(ids::KIT_KEEP)
        .small()
        .checked(fields.keep)
        .label(if in_library {
            "Replace the copy in my library"
        } else {
            "Keep a copy in my library"
        })
        .on_click(cx.listener(|this, keep: &bool, _, cx| {
            this.set_keep_in_library(*keep, cx);
        }));
    let save = Button::new(ids::KIT_SAVE)
        .label("Save")
        .commit(false, cx)
        .on_click(cx.listener(move |this, _, _, cx| {
            this.save_kit_item(project, cx);
        }));
    let cancel = Button::new(ids::KIT_CANCEL)
        .label("Cancel")
        .word(cx.theme().foreground, cx)
        .mr(-press::PAD)
        .on_click(cx.listener(|this, _, _, cx| this.close_kit_form(cx)));
    let end = h_flex()
        .w_full()
        .gap(space::S4)
        .child(save)
        .child(div().flex_1().min_w_0().child(keep))
        .child(cancel);
    let chooser = match &fields.mode {
        Mode::Edit { extra, .. } if kind == KitKind::Agent => Some(page::field(
            leaf,
            "Model",
            model_choice(extra, cx),
            None,
            cx,
        )),
        _ => None,
    };
    let hint = |text: &'static str| Some(page::hint(text, cx).into_any_element());
    v_flex()
        .w_full()
        .child(
            leaf.row(None, div().type_title().child(title))
                .pt(paper::SECTION),
        )
        .child(page::field(
            leaf,
            "Name",
            blank(ids::KIT_NAME, &fields.name).named("Name"),
            hint(NAME_HINT),
            cx,
        ))
        .child(page::field(
            leaf,
            "Description",
            blank(ids::KIT_DESCRIPTION, &fields.description).named("Description"),
            hint(DESCRIPTION_HINT),
            cx,
        ))
        .children(chooser)
        .child(page::field(
            leaf,
            "Instructions",
            instructions(view, cx),
            None,
            cx,
        ))
        .child(leaf.row(None, end).pt(space::S6))
        .into_any_element()
}

fn instructions(view: &ProjectView, cx: &Context<ProjectView>) -> impl IntoElement {
    div()
        .id(ids::KIT_BODY)
        .w_full()
        .px(space::S2)
        .rounded(radius::LG)
        .bg(fill::inset(cx))
        .child(Textarea::new(&view.forms.kit.body).appearance(false))
        .test_support()
}
