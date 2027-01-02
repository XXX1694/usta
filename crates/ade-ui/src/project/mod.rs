mod bases;
mod came;
mod checks;
mod checks_tab;
mod editor;
mod header;
mod import;
mod kit;
pub mod knowledge;
mod left_behind;
mod limits;
mod logs;
mod lost;
mod model;
mod run;
mod unfolded;
mod worktrees;

use std::collections::HashMap;

use ade_core::ProjectId;
use ade_words as say;
use gpui_kit::component::input::{InputEvent, InputState};
use gpui_kit::component::{ActiveTheme, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, Context, Entity, ScrollHandle, Subscription, Window, div};

use crate::board;
use crate::cockpit::{CenterView, Cockpit, ProjectSetup};
use crate::fault::{Notice, about_usta_file};
use crate::ids;
use crate::page;
use crate::segmented::{Segment, segmented};
use crate::tokens::space;
use crate::tongue;
use crate::widgets::quiet;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ProjectTab {
    #[default]
    Run,
    Checks,
    Scenarios,
    Kit,
    Worktrees,
}

impl ProjectTab {
    pub const ALL: [ProjectTab; 5] = [
        ProjectTab::Run,
        ProjectTab::Checks,
        ProjectTab::Scenarios,
        ProjectTab::Kit,
        ProjectTab::Worktrees,
    ];

    pub fn label(self) -> &'static str {
        match self {
            ProjectTab::Run => say::project::run_tab(),
            ProjectTab::Checks => say::project::checks(),
            ProjectTab::Scenarios => say::project::scenarios(),
            ProjectTab::Kit => say::knowledge::title(),
            ProjectTab::Worktrees => say::project::worktrees(),
        }
    }
}

struct Forms {
    run: run::RunFields,
    checks: checks::CheckFields,
    kit: kit::KitFields,
    knowledge: knowledge::Fields,
}

impl Forms {
    fn new(window: &mut Window, cx: &mut Context<ProjectView>) -> Self {
        Self {
            run: run::RunFields::new(window, cx),
            checks: checks::CheckFields::new(window, cx),
            kit: kit::KitFields::new(window, cx),
            knowledge: knowledge::Fields::new(cx),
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
    told_of: Option<ProjectId>,
    copies: unfolded::Unfolded,
    _observers: [Subscription; 3],
}

impl ProjectView {
    pub fn new(cockpit: Entity<Cockpit>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let desk = cockpit.read(cx).desk().clone();
        let sources = cockpit.read(cx).sources().clone();
        let observers = [
            cx.observe(&cockpit, |this, _, cx| {
                this.follow_knowledge(cx);
                this.follow_to_the_copies(cx);
                this.has_seen_what_came(cx);
                cx.notify();
            }),
            cx.observe(&sources, |_, _, cx| cx.notify()),
            cx.observe(&desk, |this, _, cx| {
                if this.tab == ProjectTab::Scenarios {
                    cx.notify();
                }
            }),
        ];
        Self {
            cockpit,
            tab: ProjectTab::default(),
            forms: Forms::new(window, cx),
            written_for: None,
            parked: HashMap::new(),
            scroll: ScrollHandle::new(),
            told_of: None,
            copies: unfolded::Unfolded::default(),
            _observers: observers,
        }
    }

    fn follow_to_the_copies(&mut self, cx: &mut Context<Self>) {
        let Some(project) = self.shown(cx) else {
            return;
        };
        let leads = |it: &mut Cockpit, _: &mut Context<Cockpit>| it.leads_to_copies(project);
        if self.cockpit.update(cx, leads) {
            self.show(ProjectTab::Worktrees, cx);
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
        self.look_for_scenarios(cx);
        self.look_at_knowledge(cx);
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
                    cockpit.looks_for_bases(project, cx);
                });
            }
            self.look_for_scenarios(cx);
            self.look_at_knowledge(cx);
            cx.notify();
        }
    }

    fn look_for_scenarios(&self, cx: &mut Context<Self>) {
        let view = self.cockpit.read(cx);
        let project = self.shown(cx).and_then(|id| view.state().project(id));
        let Some(root) = project.map(|project| project.root.clone()) else {
            return;
        };
        if self.tab == ProjectTab::Scenarios {
            let desk = view.desk().clone();
            desk.update(cx, |desk, cx| desk.look_around(root, cx));
        }
    }

    fn asks(&self, setup: &ProjectSetup, cx: &App) -> bool {
        match self.tab {
            ProjectTab::Run => {
                !setup.run_reviewed() || self.forms.run.edited(&setup.config.run, cx)
            }
            ProjectTab::Checks => checks_tab::asks(setup.standing()),
            ProjectTab::Kit => {
                !matches!(self.forms.kit.mode, kit::Mode::List) || self.forms.knowledge.asks()
            }
            ProjectTab::Scenarios | ProjectTab::Worktrees => false,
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
    hint: fn() -> &'static str,
    window: &mut Window,
    cx: &mut Context<ProjectView>,
) -> Entity<InputState> {
    let state = tongue::field(hint, window, cx);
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

impl ProjectView {
    pub(crate) fn running_head(&self, cx: &App) -> Option<AnyElement> {
        let view = self.cockpit.read(cx);
        let CenterView::Project(id) = view.view() else {
            return None;
        };
        let name = view.state().project(id)?.name.clone();
        page::running_head(&self.scroll, name, cx)
    }
}

impl Render for ProjectView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let Some(id) = self.shown(cx) else {
            return quiet(say::project::no_project_open(), cx).into_any_element();
        };
        let view = self.cockpit.read(cx);
        let Some(project) = view.state().project(id).cloned() else {
            return quiet(say::project::project_removed(), cx).into_any_element();
        };
        let setup = view.setup(id).cloned().unwrap_or_default();
        self.follow(id, window, cx);
        self.follow_the_decision(cx);
        self.follow_the_rule(window, cx);
        self.forms.run.sync(&setup.config.run, window, cx);
        self.lay_knowledge(window, cx);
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
            ProjectTab::Scenarios => {
                let place = (id, project.name.as_str(), project.root.as_path());
                board::saved(&self.cockpit, place, leaf, cx)
            }
            ProjectTab::Kit => kit::kit_tab(self, id, &setup, leaf, cx),
            ProjectTab::Worktrees => worktrees::worktrees_tab((self, window), id, &setup, leaf, cx),
        };
        let danger = cx.theme().danger;
        let quiet_ink = cx.theme().muted_foreground;
        let own_line = self
            .cockpit
            .read(cx)
            .keeps_its_own_status_line(id)
            .then(|| {
                page::remark(
                    leaf,
                    ids::PROJECT_OWN_LINE,
                    say::project::your_own_status_line(),
                    quiet_ink,
                )
            });
        let broken = setup
            .broken
            .as_deref()
            .zip(setup.problem.as_deref())
            .map(|(file, said)| about_usta_file(file, said));
        let problem = setup
            .problem
            .clone()
            .filter(|_| broken.is_none())
            .map(|problem| page::remark(leaf, ids::PROJECT_PROBLEM, problem, danger));
        let what_came = match self.tab {
            ProjectTab::Run => self.what_came(&project, leaf, cx),
            _ => None,
        };
        let stays_out = self.stays_out(id, leaf, cx);
        let view = self.cockpit.read(cx);
        let fault = view.fault_of_project(id).or(broken);
        let reachable = !view.is_out_of_reach(id);
        let asks = self.asks(&setup, cx) || fault.as_ref().is_some_and(|fault| fault.waits);
        let told = v_flex()
            .w_full()
            .child(header::header(self, &project, leaf, asks, cx))
            .children(fault.map(|fault| Notice::on_a_page(ids::GROUND, fault, &self.cockpit, leaf)))
            .when(reachable, |column| {
                column
                    .child(leaf.row(div().flex().child(tabs)).pt(space::S6))
                    .children(what_came)
                    .children(stays_out)
                    .children(own_line)
                    .children(problem)
                    .child(body)
            });
        page::scrolled(
            ids::PROJECT_SCROLL,
            &self.scroll,
            page::sheet(leaf, told),
            cx,
        )
        .into_any_element()
    }
}
