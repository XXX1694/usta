mod lacks;
mod list;
mod row;
mod told;

use std::hash::{DefaultHasher, Hash, Hasher};

use ade_core::ProjectId;
use ade_services::{News, Pace, Seen, Service, Watch};
use gpui_kit::prelude::*;
use gpui_kit::{Context, Entity, KeyDownEvent, ScrollHandle, Subscription, Task, Window, div};
use tokio::sync::mpsc::unbounded_channel;

use crate::cockpit::Cockpit;
use crate::focus::Walk;
use crate::ids;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Key(u64);

impl Key {
    fn of(service: &Service) -> Self {
        let mut hasher = DefaultHasher::new();
        (&service.name, &service.copy).hash(&mut hasher);
        Self(hasher.finish())
    }
}

pub struct ServicesView {
    cockpit: Entity<Cockpit>,
    of: Option<ProjectId>,
    news: Option<(ProjectId, News)>,
    order: Vec<Key>,
    is_pointed_at: bool,
    shows_others: bool,
    shared: Vec<String>,
    watch: Option<Watch>,
    starting: Option<Task<()>>,
    walk: Walk<Key>,
    scroll: ScrollHandle,
    _hears: Option<Task<()>>,
    _follows: Subscription,
}

impl ServicesView {
    pub fn new(cockpit: Entity<Cockpit>, cx: &mut Context<Self>) -> Self {
        let follows = cx.observe(&cockpit, |this, _, cx| this.follow(cx));
        Self {
            cockpit,
            of: None,
            news: None,
            order: Vec::new(),
            is_pointed_at: false,
            shows_others: false,
            shared: Vec::new(),
            watch: None,
            starting: None,
            walk: Walk::new(cx),
            scroll: ScrollHandle::new(),
            _hears: None,
            _follows: follows,
        }
    }

    pub fn is_watching(&self) -> bool {
        self.watch.is_some()
    }

    pub fn hears(&mut self, news: News, cx: &mut Context<Self>) {
        let Some(project) = self.of else {
            return;
        };
        if matches!(news, News::Seen(_)) {
            self.starting = None;
        }
        self.news = Some((project, news));
        self.lay();
        cx.notify();
    }

    fn follow(&mut self, cx: &mut Context<Self>) {
        let cockpit = self.cockpit.read(cx);
        let wanted = cockpit.services_in_view();
        let shared = wanted.map_or(Vec::new(), |project| cockpit.who_shares_services(project));
        if self.shared != shared {
            self.shared = shared;
            cx.notify();
        }
        if self.of == wanted {
            return;
        }
        self.of = wanted;
        self.watch = None;
        self._hears = None;
        self.starting = None;
        self.is_pointed_at = false;
        if let Some(project) = wanted {
            self.watch_over(project, cx);
        }
        cx.notify();
    }

    fn watch_over(&mut self, project: ProjectId, cx: &mut Context<Self>) {
        if self.news.as_ref().is_some_and(|(of, _)| *of != project) {
            self.news = None;
            self.shows_others = false;
        }
        let cockpit = self.cockpit.read(cx);
        if let Some(news) = cockpit.pretended_services(project).cloned() {
            return self.hears(news, cx);
        }
        let docker = cockpit.docker();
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

    fn seen(&self) -> Option<&Seen> {
        match self.news.as_ref()? {
            (_, News::Seen(seen)) => Some(seen),
            (_, News::Lacks { .. }) => None,
        }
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
        if !event.keystroke.modifiers.modified() && self.walk.step(key) {
            cx.stop_propagation();
            cx.notify();
        }
    }
}

impl Render for ServicesView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let news = self.news.as_ref().map(|(_, news)| news.clone());
        let body = match news {
            None => div().into_any_element(),
            Some(News::Lacks {
                lack,
                opens_its_app,
            }) => self.lacks(&lack, opens_its_app, cx),
            Some(News::Seen(seen)) => self.list(&seen, window, cx),
        };
        div()
            .id(ids::SERVICES)
            .size_full()
            .on_key_down(cx.listener(|this, event, _, cx| this.walked(event, cx)))
            .child(body)
    }
}
