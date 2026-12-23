mod changes;
mod live;
mod outputs;
mod preview;
mod run_control;
mod runtime;
mod terminal;
mod verification;

use std::collections::HashMap;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::rc::Rc;

use ade_core::{SessionId, Surface};
use gpui_kit::component::{ActiveTheme, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{App, Context, Entity, EntityId, Subscription, Window, div};

use self::outputs::Outputs;
use crate::cockpit::{Change, Cockpit, PanelTab, ShowFile};
use crate::column_head::{self, Rule};
use crate::fill;
use crate::ids;
use crate::kept::kept;
use crate::segmented::{Segment, segmented};
use crate::session::SessionView;
use crate::team::TeamView;
use crate::tokens::space;
use crate::widgets::quiet;

pub struct Panel {
    cockpit: Entity<Cockpit>,
    viewed: HashMap<(SessionId, String), u64>,
    outputs: Outputs,
    watched: Option<(EntityId, Subscription)>,
    live: Option<live::Live>,
    review: changes::ReviewState,
    team: Entity<TeamView>,
    _subscriptions: [Subscription; 4],
}

impl Panel {
    pub fn new(
        cockpit: Entity<Cockpit>,
        session: Entity<SessionView>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let team = cx.new(|cx| TeamView::new(cockpit.clone(), session, cx));
        let observer = cx.observe_in(&cockpit, window, |this, _, window, cx| {
            this.keep_drafts_per_session(window, cx);
            this.follow_device(window, cx);
            cx.notify();
        });
        let terminals = cockpit.read(cx).terminals().clone();
        let docks = cx.observe(&terminals, |_, _, cx| cx.notify());
        let changes =
            cx.subscribe_in(
                &cockpit,
                window,
                |this, _, change: &Change, window, cx| match *change {
                    Change::SessionRemoved(removed) => {
                        this.viewed.retain(|(session, _), _| *session != removed);
                        this.review.forget(removed);
                    }
                    Change::Committed(session) => this.committed(session, window, cx),
                    _ => {}
                },
            );
        let wanted = cx.subscribe(&cockpit, |this, _, file: &ShowFile, cx| {
            this.review.wanted = Some(file.clone());
            cx.notify();
        });
        Self {
            cockpit,
            viewed: HashMap::new(),
            outputs: Outputs::default(),
            watched: None,
            live: None,
            review: changes::ReviewState::new(window, cx),
            team,
            _subscriptions: [observer, changes, docks, wanted],
        }
    }

    fn watch_run(&mut self, cx: &mut Context<Self>) {
        let view = self.cockpit.read(cx);
        let shown = view.panel_tab() == PanelTab::Preview
            && view.active_surface() == Some(Surface::Runtime);
        let run = view
            .selected_session()
            .filter(|_| shown)
            .and_then(|session| runtime::run_view(self, session, cx));
        let id = run.as_ref().map(Entity::entity_id);
        if self.watched.as_ref().map(|(known, _)| *known) != id {
            self.watched =
                run.map(|run| (run.entity_id(), cx.observe(&run, |_, _, cx| cx.notify())));
        }
    }

    fn follow_needs(&self, cx: &mut Context<Self>) {
        let view = self.cockpit.read(cx);
        let shown = view.panel_tab() == PanelTab::Preview && view.panel_shown();
        let surface = view.active_surface().filter(|_| shown);
        let page = view.selected().filter(|_| surface == Some(Surface::Web));
        self.cockpit.update(cx, |cockpit, cx| {
            cockpit.look_while_shown(surface, cx);
            cockpit.knock_while_shown(page, cx);
        });
    }

    pub fn has_viewed(&self, session: SessionId, path: &str) -> bool {
        self.viewed.contains_key(&(session, path.to_owned()))
    }

    pub fn is_viewed(&self, session: SessionId, path: &str, content: u64) -> bool {
        self.viewed.get(&(session, path.to_owned())) == Some(&content)
    }

    fn set_viewed(
        &mut self,
        session: SessionId,
        path: String,
        content: Option<u64>,
        cx: &mut Context<Self>,
    ) {
        match content {
            Some(content) => self.viewed.insert((session, path), content),
            None => self.viewed.remove(&(session, path)),
        };
        cx.notify();
    }
}

impl Panel {
    pub fn is_blank(&self, cx: &App) -> bool {
        let view = self.cockpit.read(cx);
        let Some(session) = view.selected_session() else {
            return true;
        };
        match view.panel_tab() {
            PanelTab::Changes => {
                session.diff.files == 0
                    && view.git_of(session).is_none_or(|git| git.files.is_empty())
            }
            PanelTab::Preview => {
                self.outputs.steps.is_empty()
                    && self.outputs.checks.is_empty()
                    && self.screens(session.id).is_empty()
                    && runtime::run_view(self, session, cx).is_none()
            }
            PanelTab::Terminal | PanelTab::Team => false,
        }
    }

    pub fn team(&self) -> &Entity<TeamView> {
        &self.team
    }

    fn edited_files(&self) -> Rc<Vec<outputs::FileView>> {
        Rc::clone(&self.outputs.files)
    }
}

fn content_mark(content: impl Hash) -> u64 {
    let mut hasher = DefaultHasher::new();
    content.hash(&mut hasher);
    hasher.finish()
}

impl Render for Panel {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.watch_run(cx);
        self.follow_needs(cx);
        self.measure_columns(cx);
        self.step_into_diff(window);
        let theme = cx.theme();
        let view = self.cockpit.read(cx);
        let Some(session) = view.selected_session().cloned() else {
            return quiet("No session open", cx).into_any_element();
        };
        let tab = view.panel_tab();
        let all: Rc<[PanelTab]> = view.panel_tabs().collect();
        let selected = all
            .iter()
            .position(|known| *known == tab)
            .unwrap_or_default();
        let (at_work, somebody_asks) = self.team.read(cx).at_a_glance(cx);
        self.outputs
            .refresh(&session, view.state().timeline(session.id));
        let files = Rc::clone(&self.outputs.files);
        let changed = view
            .git_of(&session)
            .map_or(files.len(), |git| git.files.len());
        let steps = Rc::clone(&self.outputs.steps);
        let checks = Rc::clone(&self.outputs.checks);
        let tabs = self.cockpit.clone();
        let pick = Rc::clone(&all);
        let body = match tab {
            PanelTab::Changes => changes::changes(self, &session, cx),
            PanelTab::Preview => preview::preview(self, &session, &steps, &checks, cx),
            PanelTab::Terminal => terminal::terminal(self, &session, cx),
            PanelTab::Team => kept(&self.team),
        };
        let head = segmented(
            ids::PANEL_TABS,
            all.iter().map(|tab| {
                let (count, ink) = match tab {
                    PanelTab::Changes => (changed, theme.muted_foreground),
                    PanelTab::Team if somebody_asks => (at_work, fill::waiting(cx)),
                    PanelTab::Team => (at_work, theme.muted_foreground),
                    PanelTab::Preview | PanelTab::Terminal => (0, theme.muted_foreground),
                };
                Segment::new(tab.label()).counted(count, ink)
            }),
            selected,
            move |index: &usize, _, cx| {
                if let Some(tab) = pick.get(*index).copied() {
                    tabs.update(cx, |cockpit, cx| cockpit.show_panel(tab, cx));
                }
            },
            cx,
        );
        let row = if self.cockpit.read(cx).terminal_maximized() {
            column_head::row(&self.cockpit, space::S5, true, window, cx).gap(space::S5)
        } else {
            h_flex().px(space::S5)
        };
        v_flex()
            .size_full()
            .child(column_head::column_head(
                ids::PANEL_HEAD,
                Rule::Open,
                row.child(head),
                cx,
            ))
            .child(div().id(ids::PANEL_BODY).flex_1().min_h_0().child(body))
            .into_any_element()
    }
}
