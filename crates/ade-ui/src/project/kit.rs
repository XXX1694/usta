use ade_core::ProjectId;
use ade_project::{Draft, KitItem, KitKind};
use gpui_kit::assets::IconName;
use gpui_kit::component::WindowExt as _;
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::input::{InputState, TextareaState};
use gpui_kit::component::menu::{DropdownMenu, PopupMenuItem};
use gpui_kit::component::{ActiveTheme, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, Context, Div, Entity, SharedString, Stateful, Task, TestSupportExt, Window, div,
};

use super::{ProjectView, editor, field, import};
use crate::cockpit::ProjectSetup;
use crate::dialogs::{Weight, question};
use crate::ids;
use crate::page;
use crate::tokens::{Type, size, space};
use crate::widgets::row_icon;

const REMOVES_AGENT: &str = "Its file is deleted from the project's .claude folder.";
const REMOVES_SKILL: &str =
    "Its whole folder, with every file in it, is deleted from the project's .claude folder.";
const ABOUT: &str = "Claude Code finds them in the .claude folder";
const EMPTY: &str = "No agents or skills yet";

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
    pub(super) mode: Mode,
    pub(super) name: Entity<InputState>,
    pub(super) description: Entity<InputState>,
    pub(super) body: Entity<TextareaState>,
    pub(super) keep: bool,
    pub(super) note: Option<String>,
    pub(super) loading: Option<Task<()>>,
    pub(super) saving: bool,
}

impl KitFields {
    pub(super) fn new(window: &mut Window, cx: &mut Context<ProjectView>) -> Self {
        let body = cx.new(|cx| {
            TextareaState::new(window, cx)
                .auto_grow(8, 24)
                .placeholder("What this one does and how it should work")
        });
        Self {
            mode: Mode::List,
            name: field("code-reviewer", window, cx),
            description: field("When Claude Code should use it", window, cx),
            body,
            keep: false,
            note: None,
            loading: None,
            saving: false,
        }
    }

    pub(super) fn show(&mut self, mode: Mode) {
        self.mode = mode;
        self.note = None;
        self.saving = false;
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
        let (note, answer) = match kind {
            KitKind::Agent => (REMOVES_AGENT, "Remove agent"),
            KitKind::Skill => (REMOVES_SKILL, "Remove skill"),
        };
        window.open_alert_dialog(cx, move |alert, _, cx| {
            let (cockpit, name) = (cockpit.clone(), name.clone());
            question(alert, title.clone(), note, answer, Weight::Destructive, cx).on_ok(
                move |_, _, cx| {
                    let name = name.clone();
                    cockpit.update(cx, |cockpit, cx| {
                        cockpit.remove_from_kit(project, kind, name, cx);
                    });
                    true
                },
            )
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

fn kind_icon(kind: KitKind) -> IconName {
    match kind {
        KitKind::Agent => IconName::Bot,
        KitKind::Skill => IconName::BookOpen,
    }
}

fn item_row(project: ProjectId, item: &KitItem, cx: &Context<ProjectView>) -> Stateful<Div> {
    let quiet = cx.theme().muted_foreground;
    let kind = item.kind;
    let (edited, removed) = (item.name.clone(), item.name.clone());
    h_flex()
        .id(ids::kit_row(kind.label(), &item.name))
        .w_full()
        .min_h(size::ROW_TWO)
        .pl(space::CARD)
        .pr(space::S3)
        .py(space::S1)
        .gap(space::S3)
        .child(row_icon(kind_icon(kind)).flex_none().text_color(quiet))
        .child(
            v_flex()
                .flex_1()
                .min_w_0()
                .child(
                    div()
                        .type_body()
                        .truncate()
                        .child(SharedString::from(item.name.clone())),
                )
                .child(
                    div()
                        .type_caption()
                        .truncate()
                        .text_color(quiet)
                        .child(SharedString::from(item.description.clone())),
                ),
        )
        .child(
            div()
                .flex_none()
                .type_meta()
                .text_color(quiet)
                .child(kind_title(kind)),
        )
        .child(
            h_flex()
                .flex_none()
                .child(
                    Button::new(ids::kit_edit(kind.label(), &item.name))
                        .ghost()
                        .icon(IconName::Pencil)
                        .text_color(quiet)
                        .tooltip("Edit")
                        .on_click(cx.listener(move |this, _, window, cx| {
                            this.edit_kit_item(project, kind, edited.clone(), window, cx);
                        })),
                )
                .child(
                    Button::new(ids::kit_remove(kind.label(), &item.name))
                        .ghost()
                        .icon(IconName::Trash)
                        .text_color(quiet)
                        .tooltip("Remove")
                        .on_click(cx.listener(move |this, _, window, cx| {
                            this.confirm_kit_removal(project, kind, removed.clone(), window, cx);
                        })),
                ),
        )
}

fn suggestion(
    project: ProjectId,
    missing: &[String],
    cx: &Context<ProjectView>,
) -> Option<Stateful<Div>> {
    if missing.is_empty() {
        return None;
    }
    let add = Button::new(ids::suggestion_use("agents"))
        .outline()
        .label("Add")
        .on_click(cx.listener(move |this, _, _, cx| {
            this.add_suggested_agents(project, cx);
        }));
    Some(page::setting(
        "Suggested for this project",
        missing.join(", "),
        add,
        cx,
    ))
}

fn list(project: ProjectId, setup: &ProjectSetup, cx: &Context<ProjectView>) -> AnyElement {
    let missing = missing_agents(setup);
    let actions = h_flex()
        .gap(space::S2)
        .child(
            Button::new(ids::KIT_IMPORT)
                .ghost()
                .label("Import prompts…")
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.pick_prompts(window, cx);
                })),
        )
        .child(library_menu(project, setup, cx))
        .child(new_menu(cx));
    let none = setup
        .kit
        .is_empty()
        .then(|| page::quiet_row(ids::KIT_EMPTY, EMPTY, cx));
    let rows = setup
        .kit
        .iter()
        .map(|item| item_row(project, item, cx))
        .chain(none)
        .chain(suggestion(project, &missing, cx));
    page::noted_block(
        "In this project",
        Some(ABOUT.into()),
        Some(actions.into_any_element()),
        rows,
        cx,
    )
    .into_any_element()
}

pub(super) fn kit_tab(
    view: &ProjectView,
    project: ProjectId,
    setup: &ProjectSetup,
    cx: &Context<ProjectView>,
) -> AnyElement {
    let theme = cx.theme();
    let body = match &view.forms.kit.mode {
        Mode::List => list(project, setup, cx),
        Mode::Edit { kind, original, .. } => {
            editor::editor(view, project, *kind, original.is_some(), cx)
        }
        Mode::Import(rows) => import::import(project, rows, cx),
    };
    v_flex()
        .w_full()
        .gap(space::S4)
        .when_some(view.forms.kit.note.clone(), |column, note| {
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
