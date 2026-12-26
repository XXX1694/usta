use std::sync::Arc;

use ade_core::{AgentStatus, SessionId, TaskSession, TimelineItem, time};
use chrono::{DateTime, Utc};
use gpui_kit::Context;

use super::{CenterView, Cockpit, HomeKey, PanelTab};
use crate::signal::{self, Sign};
use crate::triage::{Kind, Matter};

#[derive(Clone, Copy, Debug)]
pub(crate) struct Place {
    view: CenterView,
    session: Option<SessionId>,
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct PanelStood {
    tab: PanelTab,
    is_hidden: bool,
}

type Since = DateTime<Utc>;

fn a_card(session: SessionId, item: &TimelineItem) -> Option<(Since, Matter)> {
    let (event, kind) = match item {
        TimelineItem::Permission(event) => (event, Kind::Permission),
        TimelineItem::Question(event) => (event, Kind::Question),
        _ => return None,
    };
    let kind = match event.waits_in_terminal() {
        true => Kind::Question,
        false => kind,
    };
    let matter = Matter {
        session,
        kind,
        card: Some(event.id),
    };
    Some((event.started_at, matter))
}

fn asked_without_a_card(session: &TaskSession, sign: Sign, asks_at_rest: bool) -> Kind {
    let asks = session.agent_status == AgentStatus::NeedsYou && session.trouble.is_none();
    match HomeKey::of(session) {
        _ if asks_at_rest => Kind::Question,
        HomeKey::NeedsYou if asks => Kind::Question,
        HomeKey::NeedsYou => Kind::Fall,
        _ if sign == Sign::Failed => Kind::Fall,
        _ => Kind::Pr,
    }
}

impl Cockpit {
    pub(super) fn sees_who_asks(&mut self) {
        let now = time::now();
        let asks = |session: &&Arc<TaskSession>| {
            let is_at_rest = matches!(HomeKey::of(session), HomeKey::Review | HomeKey::Idle);
            let timeline = self.state.timeline(session.id).filter(|_| is_at_rest);
            let turn = timeline.map(|timeline| self.turns.of(session.id, timeline));
            turn.is_some_and(|turn| turn.ends_with_a_question)
                && self.pr_told(session.id).is_none()
                && signal::known(session, self, now).sign == Sign::NeedsYou
        };
        let sessions = self.state.sessions().iter();
        let asks = sessions.filter(asks).map(|session| session.id).collect();
        self.state.asks = asks;
    }

    pub fn asks_at_rest(&self, id: SessionId) -> bool {
        self.state.asks.contains(&id)
    }

    pub fn all_that_waits(&self) -> Vec<Matter> {
        let now = time::now();
        let sessions = self.state.on_home().into_iter();
        let mut found: Vec<(Since, Matter)> = sessions
            .flat_map(|session| self.what_waits_in(session, now))
            .collect();
        found.sort_by_key(|(since, matter)| (matter.kind, *since));
        found.into_iter().map(|(_, matter)| matter).collect()
    }

    fn what_waits_in(&self, session: &Arc<TaskSession>, now: Since) -> Vec<(Since, Matter)> {
        let whole = |kind: Kind| {
            let matter = Matter {
                session: session.id,
                kind,
                card: None,
            };
            vec![(session.updated_at, matter)]
        };
        let line = signal::known(session, self, now);
        match HomeKey::told_by(line.sign, session) {
            HomeKey::NeedsYou => {
                let timeline = self.state.timeline(session.id);
                let items = timeline.into_iter().flat_map(|timeline| timeline.items());
                let open = items.filter(|item| item.awaits_user());
                let cards: Vec<_> = open.filter_map(|item| a_card(session.id, item)).collect();
                match cards.is_empty() {
                    true => whole(asked_without_a_card(
                        session,
                        line.sign,
                        self.asks_at_rest(session.id),
                    )),
                    false => cards,
                }
            }
            HomeKey::Review if self.is_of_open_variants(session.id) => Vec::new(),
            HomeKey::Review if self.pr_told(session.id).is_some() => whole(Kind::Pr),
            HomeKey::Review if self.has_changes_to_read(session) => whole(Kind::Changes),
            _ => Vec::new(),
        }
    }

    fn has_changes_to_read(&self, session: &TaskSession) -> bool {
        let is_its_own = self.has_loose_work(session);
        let is_its_own = is_its_own.or_else(|| self.has_edited(session)) != Some(false);
        let has_files = match self.git_of(session) {
            Some(view) => !view.files.is_empty(),
            None => session.diff.files > 0,
        };
        is_its_own && has_files
    }

    pub(crate) fn stands_at(&self) -> Place {
        Place {
            view: self.view,
            session: self.selected,
        }
    }

    pub(crate) fn goes_back_to(&mut self, place: Place, cx: &mut Context<Self>) {
        let known = place.session.filter(|id| self.state.session(*id).is_some());
        match (place.view, known) {
            (CenterView::Session, Some(session)) => self.open_session(session, cx),
            (CenterView::Project(project), _) => self.open_project(project, cx),
            (CenterView::Settings, _) => self.show_settings(cx),
            (view @ (CenterView::Board | CenterView::Code | CenterView::Variants(_)), _) => {
                self.view = view;
                cx.notify();
            }
            (CenterView::Home | CenterView::Session, _) => self.show_home(cx),
        }
    }

    pub(crate) fn the_panel_stands(&self) -> PanelStood {
        PanelStood {
            tab: self.panel_tab(),
            is_hidden: self.panel_collapsed,
        }
    }

    pub(crate) fn puts_the_panel_back(&mut self, stood: PanelStood, cx: &mut Context<Self>) {
        self.turn_the_panel_to(stood.tab);
        if stood.is_hidden && !self.panel_collapsed && !self.panel_is_apart() {
            self.hide_panel(cx);
        }
        cx.notify();
    }
}
