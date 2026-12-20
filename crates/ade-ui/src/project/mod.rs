mod checks;
mod editor;
mod import;
mod kit;
mod limits;
mod run;
mod worktrees;

use ade_core::ProjectId;
use gpui_kit::component::input::{Input, InputEvent, InputState};
use gpui_kit::component::scroll::ScrollableElement;
use gpui_kit::component::tab::{Tab, TabBar};
use gpui_kit::component::{ActiveTheme, Sizable, StyledExt, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{
    App, Context, Div, ElementId, Entity, SharedString, Subscription, TestSupportExt, Window, div,
};

use crate::cockpit::{CenterView, Cockpit};
use crate::ids;
use crate::theme::layout;
use crate::tokens::{Type, space};
use crate::widgets::{mono, quiet};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ProjectTab {
    #[default]
    Run,
    Checks,
    Kit,
    Worktrees,
}

impl ProjectTab {
    pub const ALL: [ProjectTab; 4] = [
        ProjectTab::Run,
        ProjectTab::Checks,
        ProjectTab::Kit,
        ProjectTab::Worktrees,
    ];

    pub fn label(self) -> &'static str {
        match self {
            ProjectTab::Run => "Run",
            ProjectTab::Checks => "Checks",
            ProjectTab::Kit => "Agents and skills",
            ProjectTab::Worktrees => "Worktrees",
        }
    }
}

pub struct ProjectView {
    cockpit: Entity<Cockpit>,
    tab: ProjectTab,
    run: run::RunFields,
    checks: checks::CheckFields,
    kit: kit::KitFields,
    _observer: Subscription,
}

impl ProjectView {
    pub fn new(cockpit: Entity<Cockpit>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let observer = cx.observe(&cockpit, |_, _, cx| cx.notify());
        Self {
            cockpit,
            tab: ProjectTab::default(),
            run: run::RunFields::new(window, cx),
            checks: checks::CheckFields::new(window, cx),
            kit: kit::KitFields::new(window, cx),
            _observer: observer,
        }
    }

    pub fn tab(&self) -> ProjectTab {
        self.tab
    }

    pub fn show(&mut self, tab: ProjectTab, cx: &mut Context<Self>) {
        if self.tab != tab {
            self.tab = tab;
            if let (ProjectTab::Worktrees, Some(project)) = (tab, self.shown(cx)) {
                self.cockpit.update(cx, |cockpit, cx| {
                    cockpit.review_worktrees(project, true, cx);
                });
            }
            cx.notify();
        }
    }

    fn shown(&self, cx: &App) -> Option<ProjectId> {
        match self.cockpit.read(cx).view() {
            CenterView::Project(project) => Some(project),
            _ => None,
        }
    }
}

fn field(
    placeholder: &'static str,
    window: &mut Window,
    cx: &mut Context<ProjectView>,
) -> Entity<InputState> {
    let state = cx.new(|cx| InputState::new(window, cx).placeholder(placeholder));
    cx.subscribe(&state, |_, _, event: &InputEvent, cx| {
        if matches!(event, InputEvent::Change) {
            cx.notify();
        }
    })
    .detach();
    state
}

fn written(state: &Entity<InputState>, cx: &App) -> String {
    state.read(cx).value().trim().to_owned()
}

fn input(id: impl Into<ElementId>, state: &Entity<InputState>) -> impl IntoElement {
    div()
        .id(id)
        .w_full()
        .child(Input::new(state).small())
        .test_support()
}

fn command_input(
    id: impl Into<ElementId>,
    state: &Entity<InputState>,
    cx: &App,
) -> impl IntoElement {
    div()
        .id(id)
        .w_full()
        .font_family(cx.theme().mono_font_family.clone())
        .child(Input::new(state).small())
        .test_support()
}

fn labeled(label: &'static str, hint: &'static str, control: impl IntoElement, cx: &App) -> Div {
    v_flex()
        .w_full()
        .gap(space::S1)
        .child(div().font_medium().child(label))
        .child(control)
        .child(
            div()
                .type_meta()
                .text_color(cx.theme().muted_foreground)
                .child(hint),
        )
}

impl Render for ProjectView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let Some(id) = self.shown(cx) else {
            return quiet("No project is open.", cx).into_any_element();
        };
        let view = self.cockpit.read(cx);
        let Some(project) = view.state().project(id).cloned() else {
            return quiet("This project left Usta.", cx).into_any_element();
        };
        let setup = view.setup(id).cloned().unwrap_or_default();
        self.run.sync(id, &setup.config.run, window, cx);
        self.kit.follow(id);
        let theme = cx.theme();
        let selected = ProjectTab::ALL
            .iter()
            .position(|known| *known == self.tab)
            .unwrap_or_default();
        let body = match self.tab {
            ProjectTab::Run => run::run_tab(self, id, &setup, cx),
            ProjectTab::Checks => checks::checks_tab(self, id, &setup, cx),
            ProjectTab::Kit => kit::kit_tab(self, id, &setup, cx),
            ProjectTab::Worktrees => worktrees::worktrees_tab(self, id, &setup, cx),
        };
        let column = v_flex()
            .w_full()
            .max_w(layout::CONTENT_WIDTH)
            .mx_auto()
            .px(space::S6)
            .py(space::S5)
            .gap(space::S5)
            .child(
                v_flex()
                    .gap(space::S1)
                    .child(
                        div()
                            .type_title()
                            .font_medium()
                            .child(SharedString::from(project.name.clone())),
                    )
                    .child(
                        mono(project.root.display().to_string(), cx)
                            .truncate()
                            .text_color(theme.muted_foreground),
                    ),
            )
            .child(
                h_flex().child(
                    TabBar::new(ids::PROJECT_TABS)
                        .segmented()
                        .small()
                        .selected_index(selected)
                        .on_click(cx.listener(|this, index: &usize, _, cx| {
                            if let Some(tab) = ProjectTab::ALL.get(*index).copied() {
                                this.show(tab, cx);
                            }
                        }))
                        .children(
                            ProjectTab::ALL
                                .iter()
                                .map(|tab| Tab::new().label(tab.label())),
                        ),
                ),
            )
            .when_some(setup.problem.clone(), |column, problem| {
                column.child(
                    div()
                        .id(ids::PROJECT_PROBLEM)
                        .type_meta()
                        .text_color(theme.danger)
                        .child(SharedString::from(problem))
                        .test_support(),
                )
            })
            .child(body);
        div()
            .id(ids::PROJECT_SCROLL)
            .size_full()
            .bg(theme.background)
            .child(column)
            .overflow_y_scrollbar()
            .into_any_element()
    }
}
