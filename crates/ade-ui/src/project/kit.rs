use ade_core::ProjectId;
use ade_project::{Draft, KitItem, KitKind};
use gpui_kit::assets::IconName;
use gpui_kit::component::WindowExt as _;
use gpui_kit::component::button::{Button, ButtonVariant, ButtonVariants};
use gpui_kit::component::input::{InputState, TextareaState};
use gpui_kit::component::menu::{DropdownMenu, PopupMenuItem};
use gpui_kit::component::{ActiveTheme, Sizable, StyledExt, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, Context, Entity, SharedString, Task, TestSupportExt, Window, div};

use super::{ProjectView, editor, field, import};
use crate::cockpit::ProjectSetup;
use crate::ids;
use crate::tokens::{Type, size, space, width};

const EMPTY: &str = "No agents or skills in this project yet.";

pub(super) struct DraftRow {
    pub(super) draft: Draft,
    pub(super) include: bool,
    pub(super) name: Entity<InputState>,
    pub(super) description: Entity<InputState>,
}

pub(super) enum Mode {
    List,
    Edit {
        kind: KitKind,
        original: Option<String>,
        extra: Vec<String>,
    },
    Import(Vec<DraftRow>),
}

pub(super) struct KitFields {
    project: Option<ProjectId>,
    pub(super) mode: Mode,
    pub(super) name: Entity<InputState>,
    pub(super) description: Entity<InputState>,
    pub(super) body: Entity<TextareaState>,
    pub(super) keep: bool,
    pub(super) note: Option<String>,
    pub(super) loading: Option<Task<()>>,
}

impl KitFields {
    pub(super) fn new(window: &mut Window, cx: &mut Context<ProjectView>) -> Self {
        let body = cx.new(|cx| {
            TextareaState::new(window, cx)
                .auto_grow(8, 24)
                .placeholder("What this one does and how it should work")
        });
        Self {
            project: None,
            mode: Mode::List,
            name: field("code-reviewer", window, cx),
            description: field("When Claude Code should use it", window, cx),
            body,
            keep: false,
            note: None,
            loading: None,
        }
    }

    pub(super) fn follow(&mut self, project: ProjectId) {
        if self.project != Some(project) {
            self.project = Some(project);
            self.mode = Mode::List;
            self.note = None;
            self.loading = None;
        }
    }
}

pub(super) fn kind_title(kind: KitKind) -> &'static str {
    match kind {
        KitKind::Agent => "Agent",
        KitKind::Skill => "Skill",
    }
}

impl ProjectView {
    pub fn add_from_library(
        &mut self,
        project: ProjectId,
        kind: KitKind,
        name: String,
        cx: &mut Context<Self>,
    ) {
        self.cockpit.update(cx, |cockpit, cx| {
            cockpit.add_from_library(project, kind, name, cx);
        });
    }

    pub fn add_suggested_agents(&mut self, project: ProjectId, cx: &mut Context<Self>) {
        let Some(setup) = self.cockpit.read(cx).setup(project).cloned() else {
            return;
        };
        for name in missing_agents(&setup) {
            self.add_from_library(project, KitKind::Agent, name, cx);
        }
    }

    pub fn confirm_kit_removal(
        &mut self,
        project: ProjectId,
        kind: KitKind,
        name: String,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let cockpit = self.cockpit.clone();
        let title = format!("Remove the {} {name}?", kind.label());
        window.open_alert_dialog(cx, move |alert, _, _| {
            let (cockpit, name) = (cockpit.clone(), name.clone());
            alert
                .confirm()
                .title(title.clone())
                .description(match kind {
                    KitKind::Agent => "Its file is deleted from the project's .claude folder.",
                    KitKind::Skill => {
                        "Its whole folder, with every file in it, is deleted from the project's .claude folder."
                    }
                })
                .ok_text("Remove")
                .ok_variant(ButtonVariant::Danger)
                .on_ok(move |_, _, cx| {
                    let name = name.clone();
                    cockpit.update(cx, |cockpit, cx| {
                        cockpit.remove_from_kit(project, kind, name, cx);
                    });
                    true
                })
        });
    }
}

fn missing_agents(setup: &ProjectSetup) -> Vec<String> {
    setup
        .suggestion
        .agents
        .iter()
        .filter(|name| !setup.in_project(KitKind::Agent, name))
        .filter(|name| {
            setup
                .library
                .iter()
                .any(|item| item.kind == KitKind::Agent && item.name == **name)
        })
        .map(|name| (*name).to_owned())
        .collect()
}

fn library_menu(
    project: ProjectId,
    setup: &ProjectSetup,
    cx: &Context<ProjectView>,
) -> impl IntoElement {
    let view = cx.weak_entity();
    let offered: Vec<KitItem> = setup
        .library
        .iter()
        .filter(|item| !setup.in_project(item.kind, &item.name))
        .cloned()
        .collect();
    Button::new(ids::KIT_ADD)
        .outline()
        .small()
        .label("Add from library")
        .dropdown_caret(true)
        .dropdown_menu(move |menu, _, _| {
            if offered.is_empty() {
                return menu.item(PopupMenuItem::new("Everything is already here").disabled(true));
            }
            offered.iter().fold(menu, |menu, item| {
                let (view, kind, name) = (view.clone(), item.kind, item.name.clone());
                menu.item(
                    PopupMenuItem::new(format!("{} · {}", item.name, kind.label())).on_click(
                        move |_, _, cx| {
                            let name = name.clone();
                            view.update(cx, |this, cx| {
                                this.add_from_library(project, kind, name, cx);
                            })
                            .ok();
                        },
                    ),
                )
            })
        })
}

fn new_menu(cx: &Context<ProjectView>) -> impl IntoElement {
    let view = cx.weak_entity();
    Button::new(ids::KIT_NEW)
        .outline()
        .small()
        .label("New")
        .dropdown_caret(true)
        .dropdown_menu(move |menu, _, _| {
            KitKind::ALL.iter().fold(menu, |menu, kind| {
                let (view, kind) = (view.clone(), *kind);
                menu.item(
                    PopupMenuItem::new(kind_title(kind)).on_click(move |_, window, cx| {
                        view.update(cx, |this, cx| this.new_kit_item(kind, window, cx))
                            .ok();
                    }),
                )
            })
        })
}

fn item_row(project: ProjectId, item: &KitItem, cx: &Context<ProjectView>) -> impl IntoElement {
    let theme = cx.theme();
    let kind = item.kind;
    let (edited, removed) = (item.name.clone(), item.name.clone());
    h_flex()
        .id(ids::kit_row(kind.label(), &item.name))
        .h(size::ROW_XL)
        .gap(space::S3)
        .border_b_1()
        .border_color(theme.border)
        .child(
            div()
                .w(width::TAG)
                .flex_none()
                .type_meta()
                .text_color(theme.muted_foreground)
                .child(kind_title(kind)),
        )
        .child(
            div()
                .flex_none()
                .font_medium()
                .child(SharedString::from(item.name.clone())),
        )
        .child(
            div()
                .flex_1()
                .min_w_0()
                .truncate()
                .text_color(theme.muted_foreground)
                .child(SharedString::from(item.description.clone())),
        )
        .child(
            Button::new(ids::kit_edit(kind.label(), &item.name))
                .ghost()
                .xsmall()
                .icon(IconName::Pencil)
                .tooltip("Edit")
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.edit_kit_item(project, kind, edited.clone(), window, cx);
                })),
        )
        .child(
            Button::new(ids::kit_remove(kind.label(), &item.name))
                .ghost()
                .xsmall()
                .icon(IconName::Trash)
                .tooltip("Remove")
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.confirm_kit_removal(project, kind, removed.clone(), window, cx);
                })),
        )
        .test_support()
}

fn list(project: ProjectId, setup: &ProjectSetup, cx: &Context<ProjectView>) -> AnyElement {
    let theme = cx.theme();
    let missing = missing_agents(setup);
    v_flex()
        .w_full()
        .gap(space::S4)
        .child(
            h_flex()
                .gap(space::S2)
                .child(library_menu(project, setup, cx))
                .child(new_menu(cx))
                .child(
                    Button::new(ids::KIT_IMPORT)
                        .outline()
                        .small()
                        .label("Import prompts…")
                        .on_click(cx.listener(move |this, _, window, cx| {
                            this.pick_prompts(window, cx);
                        })),
                ),
        )
        .when(setup.kit.is_empty(), |body| {
            body.child(div().text_color(theme.muted_foreground).child(EMPTY))
        })
        .when(!setup.kit.is_empty(), |body| {
            body.child(
                v_flex()
                    .w_full()
                    .children(setup.kit.iter().map(|item| item_row(project, item, cx))),
            )
        })
        .when(!missing.is_empty(), |body| {
            body.child(
                h_flex()
                    .gap(space::S2)
                    .type_meta()
                    .text_color(theme.muted_foreground)
                    .child(SharedString::from(format!(
                        "Suggested for this project: {}",
                        missing.join(", ")
                    )))
                    .child(
                        Button::new(ids::suggestion_use("agents"))
                            .ghost()
                            .xsmall()
                            .label("Add")
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.add_suggested_agents(project, cx);
                            })),
                    ),
            )
        })
        .into_any_element()
}

pub(super) fn kit_tab(
    view: &ProjectView,
    project: ProjectId,
    setup: &ProjectSetup,
    cx: &Context<ProjectView>,
) -> AnyElement {
    let theme = cx.theme();
    let body = match &view.kit.mode {
        Mode::List => list(project, setup, cx),
        Mode::Edit { kind, original, .. } => {
            editor::editor(view, project, *kind, original.is_some(), cx)
        }
        Mode::Import(rows) => import::import(project, rows, cx),
    };
    v_flex()
        .w_full()
        .gap(space::S4)
        .when_some(view.kit.note.clone(), |column, note| {
            column.child(
                div()
                    .id(ids::KIT_NOTE)
                    .type_meta()
                    .text_color(theme.warning)
                    .child(SharedString::from(note))
                    .test_support(),
            )
        })
        .child(body)
        .into_any_element()
}
