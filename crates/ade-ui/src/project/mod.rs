mod checks;
mod checks_tab;
mod editor;
mod header;
mod import;
mod kit;
mod limits;
mod run;
mod worktrees;

use std::collections::HashMap;

use ade_core::ProjectId;
use gpui_kit::component::ActiveTheme;
use gpui_kit::component::input::{InputEvent, InputState};
use gpui_kit::prelude::*;
use gpui_kit::{App, Context, Entity, ScrollHandle, Subscription, Window, div};

use crate::cockpit::{CenterView, Cockpit, ProjectSetup};
use crate::ids;
use crate::page;
use crate::segmented::{Segment, segmented};
use crate::tokens::space;
use crate::widgets::quiet;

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

struct Forms {
    run: run::RunFields,
    checks: checks::CheckFields,
    kit: kit::KitFields,
}

impl Forms {
    fn new(window: &mut Window, cx: &mut Context<ProjectView>) -> Self {
        Self {
            run: run::RunFields::new(window, cx),
            checks: checks::CheckFields::new(window, cx),
            kit: kit::KitFields::new(window, cx),
        }
    }
}

pub struct ProjectView {
    cockpit: Entity<Cockpit>,
    tab: ProjectTab,
    forms: Forms,
    written_for: Option<ProjectId>,
    parked: HashMap<ProjectId, Forms>,
    scroll: ScrollHandle,
    _observer: Subscription,
}

impl ProjectView {
    pub fn new(cockpit: Entity<Cockpit>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let observer = cx.observe(&cockpit, |_, _, cx| cx.notify());
        Self {
            cockpit,
            tab: ProjectTab::default(),
            forms: Forms::new(window, cx),
            written_for: None,
            parked: HashMap::new(),
            scroll: ScrollHandle::new(),
            _observer: observer,
        }
    }

    fn follow(&mut self, project: ProjectId, window: &mut Window, cx: &mut Context<Self>) {
        let Some(left) = self.written_for.replace(project) else {
            return;
        };
        if left == project {
            return;
        }
        let next = match self.parked.remove(&project) {
            Some(forms) => forms,
            None => Forms::new(window, cx),
        };
        let mut forms = std::mem::replace(&mut self.forms, next);
        forms.kit.loading = None;
        self.parked.insert(left, forms);
        let state = self.cockpit.read(cx).state();
        self.parked
            .retain(|project, _| state.project(*project).is_some());
    }

    fn forms_of(&mut self, project: ProjectId) -> Option<&mut Forms> {
        if self.written_for == Some(project) {
            Some(&mut self.forms)
        } else {
            self.parked.get_mut(&project)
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

    fn asks(&self, setup: &ProjectSetup, cx: &App) -> bool {
        match self.tab {
            ProjectTab::Run => {
                !setup.run_reviewed() || self.forms.run.edited(&setup.config.run, cx)
            }
            ProjectTab::Checks => checks_tab::asks(setup.standing()),
            ProjectTab::Kit => !matches!(self.forms.kit.mode, kit::Mode::List),
            ProjectTab::Worktrees => false,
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
        self.follow(id, window, cx);
        self.forms.run.sync(&setup.config.run, window, cx);
        let leaf = page::leaf(&self.cockpit, cx);
        let shown = cx.entity();
        let selected = ProjectTab::ALL
            .iter()
            .position(|known| *known == self.tab)
            .unwrap_or_default();
        let tabs = segmented(
            ids::PROJECT_TABS,
            ProjectTab::ALL.iter().map(|tab| Segment::new(tab.label())),
            selected,
            move |index: &usize, _, cx| {
                if let Some(tab) = ProjectTab::ALL.get(*index).copied() {
                    shown.update(cx, |this, cx| this.show(tab, cx));
                }
            },
            cx,
        );
        let body = match self.tab {
            ProjectTab::Run => run::run_tab(self, id, &setup, leaf, cx),
            ProjectTab::Checks => checks_tab::checks_tab(self, id, &setup, leaf, cx),
            ProjectTab::Kit => kit::kit_tab(self, id, &setup, leaf, cx),
            ProjectTab::Worktrees => worktrees::worktrees_tab(self, id, &setup, leaf, cx),
        };
        let danger = cx.theme().danger;
        let problem = setup
            .problem
            .clone()
            .map(|problem| page::remark(leaf, ids::PROJECT_PROBLEM, problem, danger));
        let column = leaf
            .column()
            .child(header::header(
                self,
                &project,
                leaf,
                self.asks(&setup, cx),
                cx,
            ))
            .child(leaf.row(None, div().flex().child(tabs)).pt(space::S6))
            .children(problem)
            .child(body);
        page::scrolled(ids::PROJECT_SCROLL, &self.scroll, column, cx).into_any_element()
    }
}
