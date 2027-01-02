use ade_core::ProjectId;
use ade_project::{Document, KitKind, plain_name, valid_name};
use ade_words as say;
use gpui_kit::component::button::Button;
use gpui_kit::component::checkbox::Checkbox;
use gpui_kit::component::input::Textarea;
use gpui_kit::component::{ActiveTheme, Sizable, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, Context, TestSupportExt, Window, div};

use super::kit::{AGENT_LIKE, Mode, SKILL_LIKE};
use super::model::model_choice;
use super::{ProjectView, written};
use crate::fill;
use crate::folio::blank;
use crate::ids;
use crate::page::{self, Leaf};
use crate::tokens::{Type, leaf as paper, radius, space};
use crate::voice::{Spoken as _, Spot, Stays, while_it_is};
use crate::words::Words as _;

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
        let example = match kind {
            KitKind::Agent => AGENT_LIKE,
            KitKind::Skill => SKILL_LIKE,
        };
        self.forms.kit.name.update(cx, |name, cx| {
            name.set_placeholder(example, window, cx);
        });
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
            Some(say::project::name_takes_lowercase_letters().to_owned())
        } else if description.is_empty() {
            Some(say::project::add_one_line_description().to_owned())
        } else if taken {
            Some(match kind {
                KitKind::Agent => say::project::has_this_agent(&name),
                KitKind::Skill => say::project::has_this_skill(&name),
            })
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
    let title = match (existing, kind) {
        (true, KitKind::Agent) => say::project::edit_agent(),
        (true, KitKind::Skill) => say::project::edit_skill(),
        (false, KitKind::Agent) => say::project::new_agent(),
        (false, KitKind::Skill) => say::project::new_skill(),
    };
    let keep = Checkbox::new(ids::KIT_KEEP)
        .small()
        .checked(fields.keep)
        .label(if in_library {
            say::project::replace_copy_in_library()
        } else {
            say::project::also_add_to_library()
        })
        .on_click(cx.listener(|this, keep: &bool, _, cx| {
            this.set_keep_in_library(*keep, cx);
        }));
    let save = Button::new(ids::KIT_SAVE)
        .label(say::common::save())
        .commit(false, cx)
        .on_click(cx.listener(move |this, _, _, cx| {
            this.save_kit_item(project, cx);
        }));
    let cancel = Button::new(ids::KIT_CANCEL)
        .label(say::common::cancel())
        .word(cx.theme().foreground, cx)
        .on_click(cx.listener(|this, _, _, cx| this.close_kit_form(cx)));
    let end = h_flex()
        .w_full()
        .gap(space::S2)
        .child(save)
        .child(cancel)
        .child(div().flex_1().min_w_0().pl(space::S2).child(keep));
    let chooser = match &fields.mode {
        Mode::Edit { extra, .. } if kind == KitKind::Agent => Some(page::field(
            leaf,
            say::project::model(),
            model_choice(extra, cx),
            None,
            cx,
        )),
        _ => None,
    };
    v_flex()
        .w_full()
        .child(leaf.row(div().type_title().child(title)).pt(paper::SECTION))
        .child(page::field(
            leaf,
            say::project::name(),
            blank(ids::KIT_NAME, &fields.name)
                .named(say::project::name())
                .staying(same_item(view, cx)),
            None,
            cx,
        ))
        .child(page::field(
            leaf,
            say::project::description(),
            blank(ids::KIT_DESCRIPTION, &fields.description)
                .named(say::project::description())
                .staying(same_item(view, cx)),
            None,
            cx,
        ))
        .children(chooser)
        .child(page::field(
            leaf,
            say::project::instructions(),
            instructions(view, cx),
            None,
            cx,
        ))
        .child(leaf.row(end).pt(space::S6))
        .into_any_element()
}

fn same_item(view: &ProjectView, cx: &Context<ProjectView>) -> Stays {
    let (body, turns) = (view.forms.kit.body.entity_id(), view.forms.kit.turns);
    let view = cx.weak_entity();
    while_it_is(move |cx| {
        let is_same = |view: &ProjectView, _: &App| {
            let kits = view.parked.values().chain([&view.forms]).map(|it| &it.kit);
            let mut same = kits.filter(|kit| kit.body.entity_id() == body);
            same.any(|kit| kit.turns == turns)
        };
        view.read_with(cx, is_same).unwrap_or(false)
    })
}

fn instructions(view: &ProjectView, cx: &Context<ProjectView>) -> impl IntoElement {
    let spot = Spot::text(ids::KIT_BODY, &view.forms.kit.body).staying(same_item(view, cx));
    div()
        .id(ids::KIT_BODY)
        .w_full()
        .px(space::S2)
        .rounded(radius::LG)
        .bg(fill::inset(cx))
        .child(
            Textarea::new(&view.forms.kit.body)
                .aria_label(say::project::instructions())
                .appearance(false),
        )
        .spoken(spot, cx)
        .test_support()
}
