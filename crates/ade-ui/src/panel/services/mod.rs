mod acts;
pub(crate) mod add;
mod allow;
mod errors;
mod far;
mod give;
mod lacks;
mod list;
mod log;
mod menu;
mod reader;
mod row;
mod told;
mod trouble;

use std::cell::Cell;
use std::collections::HashSet;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::path::PathBuf;
use std::rc::Rc;

use ade_core::{ProjectId, SessionId};
use ade_services::{News, Pace, Seen, Service, Watch};
use ade_words as say;
use gpui_kit::component::v_flex;
use gpui_kit::prelude::*;
use gpui_kit::{
    Context, Entity, EventEmitter, KeyDownEvent, ListState, Pixels, ScrollHandle, Subscription,
    Task, Window, div,
};
use tokio::sync::mpsc::unbounded_channel;

use crate::bar;
use crate::cockpit::Cockpit;
use crate::focus::Walk;
use crate::ids;
use crate::session::SessionView;
use crate::widgets::empty_state;
use acts::{Doing, Trouble};
use allow::Asks;
use log::OpenLog;

pub(in crate::panel) use give::name_of;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(super) struct Key(u64);

const OF_A_SOURCE: &str = "source";

pub struct Turned;

impl EventEmitter<Turned> for ServicesView {}

impl Key {
    fn of(service: &Service) -> Self {
        let mut hasher = DefaultHasher::new();
        (&service.name, &service.copy).hash(&mut hasher);
        Self(hasher.finish())
    }

    fn of_a_source(name: &str) -> Self {
        let mut hasher = DefaultHasher::new();
        (OF_A_SOURCE, name).hash(&mut hasher);
        Self(hasher.finish())
    }
}

pub struct ServicesView {
    cockpit: Entity<Cockpit>,
    of: Option<ProjectId>,
    is_in_view: bool,
    news: Option<(ProjectId, News)>,
    order: Vec<Key>,
    is_pointed_at: bool,
    stands_apart: bool,
    shows_others: bool,
    shared: Vec<String>,
    watch: Option<Watch>,
    starting: Option<Task<()>>,
    doing: Option<Doing>,
    trouble: Option<Trouble>,
    asks: Option<Asks>,
    allowing: Option<Task<()>>,
    stopped_by_hand: HashSet<Key>,
    session: Entity<SessionView>,
    chat_leads: bool,
    given: Option<Task<()>>,
    gave: Option<(String, PathBuf)>,
    told_of_strangers: HashSet<SessionId>,
    log: Option<OpenLog>,
    reopens: Option<Key>,
    rows: ListState,
    walk: Walk<Key>,
    scroll: ScrollHandle,
    in_sight: Rc<Cell<Option<(Key, Pixels)>>>,
    _hears: Option<Task<()>>,
    _follows: [Subscription; 4],
}

impl ServicesView {
    pub fn new(
        cockpit: Entity<Cockpit>,
        session: Entity<SessionView>,
        cx: &mut Context<Self>,
    ) -> Self {
        let terminals = cockpit.read(cx).terminals().clone();
        let sources = cockpit.read(cx).sources().clone();
        let follows = [
            cx.observe(&cockpit, |this, _, cx| this.follow(cx)),
            cx.observe(&terminals, |this, _, cx| this.hear_the_terminal(cx)),
            cx.observe(&session, |this, _, cx| this.see_the_field(cx)),
            cx.observe(&sources, |this, _, cx| this.follow_a_source(cx)),
        ];
        Self {
            cockpit,
            of: None,
            is_in_view: false,
            news: None,
            order: Vec::new(),
            is_pointed_at: false,
            stands_apart: false,
            shows_others: false,
            shared: Vec::new(),
            watch: None,
            starting: None,
            doing: None,
            trouble: None,
            asks: None,
            allowing: None,
            stopped_by_hand: HashSet::new(),
            session,
            chat_leads: false,
            given: None,
            gave: None,
            told_of_strangers: HashSet::new(),
            log: None,
            reopens: None,
            rows: Self::rows_of_a_log(cx),
            walk: Walk::new(cx),
            scroll: ScrollHandle::new(),
            in_sight: Rc::default(),
            _hears: None,
            _follows: follows,
        }
    }

    pub fn stands_apart(&mut self, cx: &mut Context<Self>) {
        self.stands_apart = true;
        let this = cx.weak_entity();
        cx.defer(move |cx| {
            this.update(cx, |this, cx| this.follow(cx)).ok();
        });
    }

    fn tell_of_a_list_nobody_read(&mut self, cx: &Context<Self>) {
        let sources = self.cockpit.read(cx).sources().read(cx);
        let unread = self.of.and_then(|project| sources.unread(project));
        if let Some(error) = unread.filter(|_| self.trouble.is_none()) {
            self.trouble = Some(told::could_not_be_kept(error));
        }
    }

    pub fn session(&self) -> &Entity<SessionView> {
        &self.session
    }

    pub fn services(&self) -> Vec<Service> {
        let seen = self.seen().map(|seen| seen.services.clone());
        seen.unwrap_or_default()
    }

    pub(crate) fn is_watching_over(&self, project: ProjectId) -> bool {
        self.of == Some(project) && matches!(self.news, Some((of, News::Seen(_))) if of == project)
    }

    pub fn is_watching(&self) -> bool {
        self.watch.is_some()
    }

    pub fn hears(&mut self, news: News, cx: &mut Context<Self>) {
        let Some(project) = self.of else {
            return;
        };
        let is_there = matches!(news, News::Seen(_));
        self.news = Some((project, news));
        self.lay();
        if is_there {
            self.starting = None;
            if self.is_in_view {
                self.follow_the_log(cx);
            }
        } else if self.far_log().is_none() {
            self.put_the_log_away();
        }
        cx.emit(Turned);
        cx.notify();
    }

    fn follow(&mut self, cx: &mut Context<Self>) {
        let cockpit = self.cockpit.read(cx);
        let is_here = cockpit.panel_is_apart() == self.stands_apart;
        let in_view = cockpit.services_in_view().filter(|_| is_here);
        let is_told_in_the_bar = is_here && !self.stands_apart && bar::is_shown(cockpit, cx);
        let of_the_chat = self
            .of
            .filter(|project| is_told_in_the_bar && cockpit.shown_project() == Some(*project));
        let wanted = in_view.or(of_the_chat);
        let shared = wanted.map_or(Vec::new(), |project| cockpit.who_shares_services(project));
        if self.shared != shared {
            self.shared = shared;
            cx.notify();
        }
        let was_in_view = std::mem::replace(&mut self.is_in_view, in_view.is_some());
        if self.of == wanted {
            match (was_in_view, self.is_in_view) {
                (true, false) => self.put_the_log_away(),
                (false, true) => {
                    let told = wanted.and_then(|project| {
                        let cockpit = self.cockpit.read(cx);
                        cockpit.pretended_services(project).cloned()
                    });
                    match told {
                        Some(news) => self.hears(news, cx),
                        None => self.follow_the_log(cx),
                    }
                    self.follow_a_source(cx);
                }
                _ => {}
            }
            return;
        }
        self.of = wanted;
        self.watch = None;
        self._hears = None;
        self.starting = None;
        self.is_pointed_at = false;
        self.put_the_log_away();
        if let Some(project) = wanted {
            self.watch_over(project, cx);
            self.follow_a_source(cx);
        }
        cx.notify();
    }

    fn watch_over(&mut self, project: ProjectId, cx: &mut Context<Self>) {
        if self.news.as_ref().is_some_and(|(of, _)| *of != project) {
            self.news = None;
            self.shows_others = false;
            self.reopens = None;
            self.trouble = None;
            self.asks = None;
            self.stopped_by_hand.clear();
        }
        let cockpit = self.cockpit.read(cx);
        if let Some(news) = cockpit.pretended_services(project).cloned() {
            return self.hears(news, cx);
        }
        if cockpit.compose_file_of(project).is_none() {
            return;
        }
        let docker = cockpit.docker(cx);
        let (Some(finds), Some(place)) = (docker, cockpit.place_of_services(project)) else {
            return;
        };
        let (tells, mut told) = unbounded_channel();
        let tells = move |news| {
            let _ = tells.send(news);
        };
        self.watch = Some(Watch::over(place, Pace::default(), move || finds(), tells));
        self._hears = Some(cx.spawn(async move |this, cx| {
            while let Some(news) = told.recv().await {
                let heard = this.update(cx, |this, cx| this.hears(news, cx));
                if heard.is_err() {
                    return;
                }
            }
        }));
    }

    fn follow_a_source(&mut self, cx: &mut Context<Self>) {
        if self.of.is_none() {
            return;
        }
        let wanted = self.reopens.filter(|key| self.is_far(*key, cx));
        if let Some(key) = wanted {
            self.reopens = None;
            self.open_a_far_log(key, cx);
        }
        self.follow_a_far_log(cx);
        self.tell_of_a_list_nobody_read(cx);
        cx.notify();
    }

    fn put_the_log_away(&mut self) {
        if let Some(log) = self.log.take() {
            self.reopens = Some(log.key);
        }
    }

    fn seen(&self) -> Option<&Seen> {
        match self.news.as_ref()? {
            (_, News::Seen(seen)) => Some(seen),
            (_, News::Lacks { .. }) => None,
        }
    }

    fn service(&self, key: Key) -> Option<&Service> {
        let mut services = self.seen()?.services.iter();
        services.find(|service| Key::of(service) == key)
    }

    fn lay(&mut self) {
        let fresh: Vec<Key> = match self.seen() {
            Some(seen) => seen.services.iter().map(Key::of).collect(),
            None => Vec::new(),
        };
        if !self.is_pointed_at {
            self.order = fresh;
            return;
        }
        self.order.retain(|key| fresh.contains(key));
        for key in fresh {
            if !self.order.contains(&key) {
                self.order.push(key);
            }
        }
    }

    fn points(&mut self, is_there: bool, cx: &mut Context<Self>) {
        self.is_pointed_at = is_there;
        let before = self.order.clone();
        self.lay();
        if self.order != before {
            cx.notify();
        }
    }

    fn walked(&mut self, event: &KeyDownEvent, cx: &mut Context<Self>) {
        let key = event.keystroke.key.as_str();
        if event.keystroke.modifiers.modified() {
            return;
        }
        let is_heard = match key {
            "escape" => self.close_the_log(cx),
            _ => self.walk.step(key),
        };
        if is_heard {
            cx.stop_propagation();
            cx.notify();
        }
    }
}

impl Render for ServicesView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let news = self.news.as_ref().map(|(_, news)| news.clone());
        let is_listed = matches!(news, Some(News::Seen(_)));
        let body = match news {
            None if self.watch.is_some() => {
                empty_state(say::services::reading(), None, cx).into_any_element()
            }
            None => div().into_any_element(),
            Some(News::Lacks {
                lack,
                opens_its_app,
            }) => self.lacks(&lack, opens_its_app, cx),
            Some(News::Seen(seen)) => self.list(&seen, window, cx),
        };
        let alone = (!is_listed).then(|| self.far_alone(window, cx)).flatten();
        v_flex()
            .id(ids::SERVICES)
            .size_full()
            .on_key_down(cx.listener(|this, event, _, cx| this.walked(event, cx)))
            .child(body)
            .children(alone)
            .children(self.reader(cx))
    }
}
