use ade_core::ProjectId;
use ade_project::{Draft, KitItem, KitKind};
use ade_words as say;
use gpui_kit::component::button::Button;
use gpui_kit::component::input::{InputState, TextareaState};
use gpui_kit::component::menu::{DropdownMenu, PopupMenuItem};
use gpui_kit::component::{ActiveTheme, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, Context, Div, Entity, SharedString, Stateful, Task, Window};

use super::knowledge::knowledge_tab;
use super::{ProjectView, editor, field, import};
use crate::cockpit::ProjectSetup;
use crate::dialogs::{Question, Weight, ask};
use crate::ids;
use crate::page::{self, Leaf};
use crate::role::Role;
use crate::tokens::{Type, press, space};
use crate::widgets::row_icon;
use crate::words::Words as _;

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
    pub(super) turns: u64,
}

impl KitFields {
    pub(super) fn new(window: &mut Window, cx: &mut Context<ProjectView>) -> Self {
        let body = cx.new(|cx| TextareaState::new(window, cx).auto_grow(8, 24));
        Self {
            mode: Mode::List,
            name: field(|| "code-reviewer", window, cx),
            description: field(say::project::when_claude_code_should, window, cx),
            body,
            keep: false,
            note: None,
            loading: None,
            saving: false,
            turns: 0,
        }
    }

    pub(super) fn show(&mut self, mode: Mode) {
        self.mode = mode;
        self.turns += 1;
        self.note = None;
        self.saving = false;
    }
}

pub(super) fn kind_title(kind: KitKind) -> &'static str {
    match kind {
        KitKind::Agent => say::project::agent(),
        KitKind::Skill => say::project::skill(),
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
        let (note, answer) = match kind {
            KitKind::Agent => (
                say::project::its_file_in_projects(),
                say::project::remove_agent(),
            ),
            KitKind::Skill => (
                say::project::its_folder_in_projects(),
                say::project::remove_skill(),
            ),
        };
        let question = Question {
            title: match kind {
                KitKind::Agent => say::project::remove_the_agent(&name),
                KitKind::Skill => say::project::remove_the_skill(&name),
            }
            .into(),
            note: note.into(),
            answer,
            weight: Weight::Destructive,
        };
        let cockpit = self.cockpit.clone();
        ask(question, window, cx, move |_, cx| {
            let name = name.clone();
            cockpit.update(cx, |cockpit, cx| {
                cockpit.remove_from_kit(project, kind, name, cx);
            });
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
        .label(say::project::add_from_library())
        .word(cx.theme().foreground, cx)
        .opens(cx)
        .dropdown_menu(move |menu, _, _| {
            if offered.is_empty() {
                return menu.item(PopupMenuItem::new(say::project::all_of_it_is()).disabled(true));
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
        .label(say::project::new())
        .word(cx.theme().foreground, cx)
        .opens(cx)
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

pub(super) fn suggested(
    project: ProjectId,
    setup: &ProjectSetup,
    cx: &Context<ProjectView>,
) -> Option<Stateful<Div>> {
    let missing = missing_agents(setup);
    if missing.is_empty() {
        return None;
    }
    let add = Button::new(ids::suggestion_use("agents"))
        .label(say::project::add())
        .word(cx.theme().foreground, cx)
        .mr(-press::PAD)
        .on_click(cx.listener(move |this, _, _, cx| {
            this.add_suggested_agents(project, cx);
        }));
    let names = h_flex()
        .flex_1()
        .min_w_0()
        .flex_wrap()
        .gap_x(space::S5)
        .children(missing.iter().map(|name| {
            h_flex()
                .gap(space::S3)
                .type_body()
                .child(row_icon(Role::of(name).icon()).text_color(cx.theme().muted_foreground))
                .child(SharedString::from(name.clone()))
        }));
    Some(
        page::entry(ids::setting(say::project::suggested()))
            .child(names)
            .child(add),
    )
}

pub(super) fn tools(project: ProjectId, setup: &ProjectSetup, cx: &Context<ProjectView>) -> Div {
    h_flex()
        .child(new_menu(cx))
        .child(library_menu(project, setup, cx))
        .child(
            Button::new(ids::KIT_IMPORT)
                .label(say::project::import_prompts_dots())
                .word(cx.theme().foreground, cx)
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.pick_prompts(window, cx);
                })),
        )
}

pub(super) fn kit_tab(
    view: &ProjectView,
    project: ProjectId,
    setup: &ProjectSetup,
    leaf: Leaf,
    cx: &Context<ProjectView>,
) -> AnyElement {
    let ink = cx.theme().danger;
    let note = view.forms.kit.note.clone();
    let body = match &view.forms.kit.mode {
        Mode::List => return knowledge_tab(view, project, setup, leaf, cx),
        Mode::Edit { kind, original, .. } => {
            editor::editor(view, project, *kind, original.is_some(), leaf, cx)
        }
        Mode::Import(rows) => import::import(project, rows, leaf, cx),
    };
    v_flex()
        .w_full()
        .children(note.map(|note| page::remark(leaf, ids::KIT_NOTE, note, ink)))
        .child(body)
        .into_any_element()
}
