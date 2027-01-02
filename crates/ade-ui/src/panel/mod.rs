mod apart;
mod board_button;
pub(crate) mod changes;
mod live;
pub(crate) mod new_tab;
mod of_request;
mod outputs;
pub(crate) mod phone_log;
mod pointing;
mod preview;
mod reloads;
mod run_control;
mod runtime;
pub(crate) mod services;
mod still;
mod terminal;
mod trees;
mod turn;
mod verification;
mod wired;

use std::cell::Cell;
use std::collections::HashMap;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::rc::Rc;

use ade_core::{SessionId, Surface, TaskSession};
use ade_words as say;
use gpui_kit::component::{ActiveTheme, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{App, Context, Entity, EntityId, Pixels, Subscription, TestSupportExt, Window, div};

use self::outputs::{FileView, Outputs};
pub use self::phone_log::PhoneLog;
pub use self::services::ServicesView;
pub use self::trees::Trees;
use self::turn::Coming;
use crate::cockpit::{Change, Cockpit, PanelTab, ShowFile};
use crate::column_head::{self, Rule};
use crate::ids;
use crate::kept::kept;
use crate::motion::now;
use crate::segmented::{Segment, segmented_within};
use crate::session::SessionView;
use crate::team::TeamView;
use crate::tokens::space;
use crate::widgets::quiet;

pub struct Panel {
    cockpit: Entity<Cockpit>,
    chat: Entity<SessionView>,
    chat_leads: bool,
    viewed: HashMap<(SessionId, String), u64>,
    outputs: Outputs,
    watched: Option<(EntityId, Subscription)>,
    live: Option<live::Live>,
    review: changes::ReviewState,
    shows_more_steps: bool,
    stage_tall: Rc<Cell<Pixels>>,
    turned: turn::Turned,
    team: Entity<TeamView>,
    services: Entity<ServicesView>,
    phone_log: Entity<PhoneLog>,
    trees: Trees,
    _subscriptions: [Subscription; 8],
}

impl Panel {
    pub fn new(
        cockpit: Entity<Cockpit>,
        session: Entity<SessionView>,
        trees: Trees,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let team = cx.new(|cx| TeamView::new(cockpit.clone(), session.clone(), cx));
        let services = cx.new(|cx| ServicesView::new(cockpit.clone(), session.clone(), cx));
        let phone_log = cx.new(|cx| PhoneLog::new(cockpit.clone(), window, cx));
        let observer = cx.observe_in(&cockpit, window, |this, _, window, cx| {
            this.keep_drafts_per_session(window, cx);
            this.name_the_commit(window, cx);
            this.rests_when_nobody_looks(cx);
            this.follow_the_acts(cx);
            this.follow_the_checks(cx);
            this.follow_device(window, cx);
            this.follow_the_services(cx);
            this.follow_the_log(cx);
            this.trees.are_looked_at(&this.cockpit, cx);
            cx.notify();
        });
        let commits = cx.observe(trees.commits(), |_, _, cx| cx.notify());
        let files = cx.observe(trees.files(), |_, _, cx| cx.notify());
        let chat = cx.observe(&session, |this, chat, cx| {
            if this.chat_leads != chat.read(cx).leads(cx) {
                cx.notify();
            }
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
                    Change::PrMade(session) => this.review.lets_the_form_go(session),
                    _ => {}
                },
            );
        let turned = cx.subscribe(&services, |_, _, _: &services::Turned, cx| cx.notify());
        let wanted = cx.subscribe(&cockpit, |this, _, file: &ShowFile, cx| {
            this.review.wanted = Some(file.clone());
            cx.notify();
        });
        Self {
            cockpit,
            chat: session,
            chat_leads: false,
            viewed: HashMap::new(),
            outputs: Outputs::default(),
            watched: None,
            live: None,
            review: changes::ReviewState::new(window, cx),
            shows_more_steps: false,
            stage_tall: Rc::default(),
            turned: turn::Turned::default(),
            team,
            services,
            phone_log,
            trees,
            _subscriptions: [
                observer, chat, changes, docks, wanted, turned, commits, files,
            ],
        }
    }

    fn comes(&mut self, tab: PanelTab, place: usize, window: &Window, cx: &App) -> Option<Coming> {
        let change = turn::Change {
            by_keys: window.last_input_was_keyboard(),
            still: cx.reduce_motion(),
        };
        let coming = self.turned.follows(tab, place, change, now(cx));
        if coming.is_some() {
            window.request_animation_frame();
        }
        coming
    }

    fn watch_run(&mut self, cx: &mut Context<Self>) {
        let view = self.cockpit.read(cx);
        let shown = view.panel_tab() == PanelTab::Preview
            && view.active_surface() == Some(Surface::Runtime);
        let run = view
            .session_of_the_panel()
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
        let page = view
            .panel_session()
            .filter(|_| surface == Some(Surface::Web));
        self.cockpit.update(cx, |cockpit, cx| {
            cockpit.look_while_shown(surface, cx);
            cockpit.look_for_phones(shown, cx);
            cockpit.knock_while_shown(page, cx);
        });
    }

    fn follow_the_services(&self, cx: &mut Context<Self>) {
        let view = self.cockpit.read(cx);
        let shown = view.panel_tab() == PanelTab::Preview && view.panel_shown();
        self.cockpit
            .update(cx, |cockpit, cx| cockpit.look_for_services(shown, cx));
    }

    fn follow_the_log(&self, cx: &mut Context<Self>) {
        let view = self.cockpit.read(cx);
        let shown = view.panel_tab() == PanelTab::Preview && view.panel_shown();
        let session = view.panel_session().filter(|_| shown);
        let source = session.and_then(|session| {
            let source = view.log_source(session, view.active_surface(), cx);
            Some((session, source?))
        });
        self.phone_log
            .update(cx, |log, cx| log.is_about(source, cx));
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
        self.folds_a_file(session, &path, content.is_none(), cx);
        match content {
            Some(content) => self.viewed.insert((session, path), content),
            None => self.viewed.remove(&(session, path)),
        };
        cx.notify();
    }
}

impl Panel {
    pub fn team(&self) -> &Entity<TeamView> {
        &self.team
    }

    pub fn services(&self) -> &Entity<ServicesView> {
        &self.services
    }

    pub fn phone_log(&self) -> &Entity<PhoneLog> {
        &self.phone_log
    }

    pub fn trees(&self) -> &Trees {
        &self.trees
    }

    fn edited_files(&mut self, session: &TaskSession, cx: &App) -> Rc<Vec<Rc<FileView>>> {
        let timeline = self.cockpit.read(cx).state().timeline(session.id);
        self.outputs.files(session, timeline)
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
        self.measure_columns(window, cx);
        self.step_into_diff(window);
        self.see_who_writes(window, cx);
        self.chat_leads = self.chat.read(cx).leads(cx);
        self.seats_the_terminal(window, cx);
        let quiet_ink = cx.theme().muted_foreground;
        let view = self.cockpit.read(cx);
        let tab = view.panel_tab();
        let Some(session) = view.session_of_the_panel().cloned() else {
            return match tab.is_of_the_project() {
                true => self.alone_with_the_project(tab, window, cx),
                false => quiet(say::panel::no_session_open(), cx).into_any_element(),
            };
        };
        let all: Rc<[PanelTab]> = view.panel_tabs(cx).collect();
        let selected = all
            .iter()
            .position(|known| *known == tab)
            .unwrap_or_default();
        let comes = self.comes(tab, selected, window, cx);
        let view = self.cockpit.read(cx);
        let at_work = self.team.read(cx).at_work(cx);
        let tells_the_team = tab == PanelTab::Team;
        let timeline = view.state().timeline(session.id);
        let tabs = self.cockpit.clone();
        let pick = Rc::clone(&all);
        let body = match tab {
            PanelTab::Changes => match self.edits_of_a_request(&session, cx) {
                Some(edits) => edits,
                None => {
                    let changes = changes::changes(self, &session, cx);
                    self.goes_on_moving(window, cx);
                    changes
                }
            },
            PanelTab::Preview => {
                let told = self.outputs.told(&session, timeline);
                preview::preview(self, &session, &told.steps, &told.checks, (&*window, &*cx))
            }
            PanelTab::Terminal => terminal::terminal(self, &session, cx),
            PanelTab::Team => kept(&self.team),
            PanelTab::Chat => self.chat.clone().into_any_element(),
            PanelTab::Commits | PanelTab::Files => self.of_the_project(tab, window, cx),
        };
        let segments: Vec<Segment> = all
            .iter()
            .map(|tab| {
                let (count, ink) = match tab {
                    PanelTab::Team if !tells_the_team => (at_work, quiet_ink),
                    _ => (0, quiet_ink),
                };
                let segment = Segment::new(tab.label())
                    .counted(count, ink)
                    .about(session.id);
                match tab {
                    PanelTab::Team => segment.or_shorter(say::cockpit::team_in_short()),
                    _ => segment,
                }
            })
            .collect();
        let head = segmented_within(
            self.room_for_tabs(window, cx),
            ids::PANEL_TABS,
            segments,
            selected,
            move |index: &usize, window, cx| {
                if let Some(tab) = pick.get(*index).copied() {
                    tabs.update(cx, |cockpit, cx| cockpit.pick_panel(tab, window, cx));
                }
            },
            (&*window, &**cx),
        );
        let view = self.cockpit.read(cx);
        let row = if view.panel_is_whole() {
            column_head::row(space::S5).gap(space::S5)
        } else if view.panel_is_apart() {
            h_flex().pl(column_head::lights_room(window)).pr(space::S3)
        } else {
            h_flex().pl(space::S5).pr(space::S3)
        };
        let way = (!view.panel_is_whole()).then(|| self.way_apart(cx));
        let back = view
            .team_is_whole()
            .then(|| self.team.read(cx).way_back(cx));
        let whose = self.whose_it_is(&session, cx);
        let whose = whose.filter(|_| !tab.is_of_the_project());
        let air = whose.is_none().then(|| div().flex_1());
        let row = match back.flatten() {
            Some(back) => row.child(back),
            None => row.child(head).children(air).children(whose).children(way),
        };
        let page = div().id(ids::PANEL_BODY).flex_1().min_h_0().child(body);
        v_flex()
            .size_full()
            .child(column_head::column_head(
                ids::PANEL_HEAD,
                Rule::Open,
                row,
                cx,
            ))
            .child(turn::coming(page, comes).test_support())
            .into_any_element()
    }
}
