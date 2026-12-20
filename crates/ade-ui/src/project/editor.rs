use ade_core::ProjectId;
use ade_project::{Document, KitKind, plain_name, valid_name};
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::checkbox::Checkbox;
use gpui_kit::component::input::Textarea;
use gpui_kit::component::{ActiveTheme, Sizable, StyledExt, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, Context, SharedString, TestSupportExt, Window, div};

use super::kit::{Mode, kind_title};
use super::{ProjectView, input, labeled, written};
use crate::ids;
use crate::tokens::{radius, space};

const NAME_HINT: &str = "Lowercase letters, digits and dashes. It is the file's name.";
const DESCRIPTION_HINT: &str = "One line. Claude Code reads it to decide when to use this.";
const BAD_NAME: &str = "The name takes lowercase letters, digits and dashes only.";
const NO_DESCRIPTION: &str = "Add a one-line description so Claude Code knows when to use it.";

impl ProjectView {
    fn fill_editor(&mut self, document: &Document, window: &mut Window, cx: &mut Context<Self>) {
        let fields = &self.kit;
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
        self.kit.mode = Mode::Edit {
            kind,
            original: None,
            extra: Vec::new(),
        };
        self.kit.keep = false;
        self.kit.note = None;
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
        self.kit.loading = Some(window.spawn(cx, async move |cx| {
            let read = read.await;
            cx.update(|window, cx| {
                view.update(cx, |this, cx| {
                    match read {
                        Ok(document) => {
                            this.fill_editor(&document, window, cx);
                            this.kit.mode = Mode::Edit {
                                kind,
                                original: Some(listed.clone()),
                                extra: document.extra,
                            };
                            this.kit.keep = false;
                            this.kit.note = None;
                        }
                        Err(problem) => this.kit.note = Some(problem),
                    }
                    cx.notify();
                })
                .ok();
            })
            .ok();
        }));
    }

    pub fn close_kit_form(&mut self, cx: &mut Context<Self>) {
        self.kit.mode = Mode::List;
        self.kit.note = None;
        cx.notify();
    }

    pub fn set_keep_in_library(&mut self, keep: bool, cx: &mut Context<Self>) {
        self.kit.keep = keep;
        cx.notify();
    }

    pub fn save_kit_item(&mut self, project: ProjectId, cx: &mut Context<Self>) {
        let Mode::Edit {
            kind,
            original,
            extra,
        } = &self.kit.mode
        else {
            return;
        };
        let (kind, original, extra) = (*kind, original.clone(), extra.clone());
        let name = written(&self.kit.name, cx);
        let description = written(&self.kit.description, cx);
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
            self.kit.note = problem;
            cx.notify();
            return;
        }
        let document = Document {
            name,
            description,
            extra,
            body: self.kit.body.read(cx).value().to_string(),
        };
        let keep = self.kit.keep;
        self.cockpit.update(cx, |cockpit, cx| {
            cockpit.save_kit_items(project, kind, vec![document], original, keep, cx);
        });
        self.close_kit_form(cx);
    }
}

pub(super) fn editor(
    view: &ProjectView,
    project: ProjectId,
    kind: KitKind,
    existing: bool,
    cx: &Context<ProjectView>,
) -> AnyElement {
    let fields = &view.kit;
    let theme = cx.theme();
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
    v_flex()
        .w_full()
        .gap(space::S5)
        .child(div().font_medium().child(SharedString::from(title)))
        .child(labeled(
            "Name",
            NAME_HINT,
            input(ids::KIT_NAME, &fields.name),
            cx,
        ))
        .child(labeled(
            "Description",
            DESCRIPTION_HINT,
            input(ids::KIT_DESCRIPTION, &fields.description),
            cx,
        ))
        .child(
            v_flex()
                .w_full()
                .gap(space::S1)
                .child(div().font_medium().child(kind_title(kind)))
                .child(
                    div()
                        .id(ids::KIT_BODY)
                        .w_full()
                        .px(space::S2)
                        .py(space::S1)
                        .rounded(radius::MD)
                        .border_1()
                        .border_color(theme.border)
                        .child(Textarea::new(&fields.body).appearance(false))
                        .test_support(),
                ),
        )
        .child(
            Checkbox::new(ids::KIT_KEEP)
                .checked(fields.keep)
                .label(if in_library {
                    "Replace the copy in my library"
                } else {
                    "Keep a copy in my library"
                })
                .on_click(cx.listener(|this, keep: &bool, _, cx| {
                    this.set_keep_in_library(*keep, cx);
                })),
        )
        .child(
            h_flex()
                .gap(space::S2)
                .child(
                    Button::new(ids::KIT_SAVE)
                        .primary()
                        .small()
                        .label("Save")
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.save_kit_item(project, cx);
                        })),
                )
                .child(
                    Button::new(ids::KIT_CANCEL)
                        .ghost()
                        .small()
                        .label("Cancel")
                        .on_click(cx.listener(|this, _, _, cx| this.close_kit_form(cx))),
                ),
        )
        .into_any_element()
}
