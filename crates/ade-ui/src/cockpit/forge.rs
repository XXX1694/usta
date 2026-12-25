use std::collections::HashMap;
use std::sync::Arc;

use ade_core::forge::{Followed, PrId};
use ade_core::{BusEvent, BusRecv, SessionId, Store, StoreAsk, TaskSession};
use ade_forge::{Doors, Keeper, News, Place};
use gpui_kit::{AppContext as _, Context, Task};

use super::{Cockpit, GitView};
use crate::forge::doors_of_this_mac;

const ORIGIN: &str = "origin/";

struct Told {
    place: Option<Place>,
    ahead: u32,
    named: Option<PrId>,
}

#[derive(Default)]
pub(super) struct Forge {
    keeper: Option<Keeper>,
    doors: Option<Arc<dyn Doors>>,
    followed: HashMap<SessionId, Arc<Followed>>,
    told: HashMap<SessionId, Told>,
    shown: Option<SessionId>,
    writing: Option<Task<()>>,
}

fn place_in(git: &GitView, session: &TaskSession) -> Option<Place> {
    let branch = git.snapshot.branch.clone().filter(|_| !git.on_base())?;
    let own = format!("{ORIGIN}{branch}");
    Some(Place {
        repo: git.repo.clone()?,
        is_pushed: git.snapshot.upstream.as_ref() == Some(&own),
        root: session.project_root.clone(),
        branch,
    })
}

impl Forge {
    fn knows(&self, session: SessionId, place: &Place) -> bool {
        let known = self.followed.get(&session);
        known.is_some_and(|known| known.repo == place.repo && known.branch == place.branch)
    }

    fn looks_at(&mut self, keeper: &Keeper, session: SessionId, place: Option<Place>) -> bool {
        let is_known = place.as_ref().is_some_and(|it| self.knows(session, it));
        keeper.looks_at(session, place);
        match self.followed.get(&session).filter(|_| is_known) {
            Some(known) => {
                keeper.remembers(session, Followed::clone(known));
                false
            }
            None => self.followed.remove(&session).is_some(),
        }
    }
}

impl Cockpit {
    pub fn follow_the_prs_of_this_mac(&mut self, cx: &mut Context<Self>) {
        let shell = self.terminals.read(cx).shell().to_owned();
        self.follow_prs(Arc::new(doors_of_this_mac(shell)), cx);
    }

    pub fn follow_prs(&mut self, doors: Arc<dyn Doors>, cx: &mut Context<Self>) {
        let Some(bus) = self.bus.clone() else {
            return;
        };
        let tells = move |news: News| {
            let followed = news.followed.map(Arc::new);
            bus.publish(BusEvent::Forge(news.session, followed));
        };
        self.forge.doors = Some(Arc::clone(&doors));
        match Keeper::start(doors, tells) {
            Ok(keeper) => {
                keeper.window(true);
                self.forge.keeper = Some(keeper);
                self.forge.told.clear();
                self.follow_the_branches(cx);
                cx.notify();
            }
            Err(error) => tracing::warn!(%error, "pull requests are not followed"),
        }
    }

    pub(super) fn doors(&self) -> Option<Arc<dyn Doors>> {
        self.forge.doors.clone()
    }

    pub fn pr_of(&self, session: SessionId) -> Option<&Arc<Followed>> {
        self.forge.followed.get(&session)
    }

    pub(super) fn read_the_prs(&mut self, store: Arc<Store>, cx: &mut Context<Self>) {
        let read = cx.background_spawn(async move { store.prs() });
        cx.spawn(async move |this, cx| match read.await {
            Ok(prs) => {
                this.update(cx, |this, cx| {
                    for (session, followed) in prs {
                        let known = this.forge.followed.entry(session);
                        known.or_insert_with(|| Arc::new(followed));
                    }
                    this.forge.told.clear();
                    this.follow_the_branches(cx);
                    cx.notify();
                })
                .ok();
            }
            Err(error) => tracing::warn!(%error, "the known pull requests could not be read"),
        })
        .detach();
    }

    pub(super) fn hear_prs(&mut self, batch: &[BusRecv], cx: &Context<Self>) {
        let mut asks = Vec::new();
        for message in batch {
            match message {
                BusRecv::Event(BusEvent::Forge(session, news)) => {
                    self.deeds.hears(*session, news.as_deref());
                    match news {
                        Some(news) => self.forge.followed.insert(*session, Arc::clone(news)),
                        None => self.forge.followed.remove(session),
                    };
                    asks.push(StoreAsk::Pr {
                        session: *session,
                        followed: news.as_ref().map(|news| Box::new(Followed::clone(news))),
                    });
                }
                BusRecv::Event(BusEvent::SessionDeleted(session)) => {
                    self.forge.followed.remove(session);
                    self.forge.told.remove(session);
                    if let Some(keeper) = &self.forge.keeper {
                        keeper.looks_at(*session, None);
                    }
                }
                _ => {}
            }
        }
        if self.forge.keeper.is_some() {
            self.write_the_prs(asks, cx);
        }
    }

    pub(super) fn write_the_prs(&mut self, asks: Vec<StoreAsk>, cx: &Context<Self>) {
        let Some(pen) = self.pen.clone().filter(|_| !asks.is_empty()) else {
            return;
        };
        let before = self.forge.writing.take();
        self.forge.writing = Some(cx.background_spawn(async move {
            if let Some(before) = before {
                before.await;
            }
            for ask in asks {
                if let Err(error) = pen.clone().writes(ask).await {
                    tracing::warn!(%error, "what is known of a PR was not kept");
                }
            }
        }));
    }

    pub(super) fn follow_the_branches(&mut self, cx: &mut Context<Self>) {
        let Some(keeper) = self.forge.keeper.take() else {
            return;
        };
        let sessions = self.state.sessions().to_vec();
        let let_go = sessions
            .iter()
            .filter(|session| self.follow_the_branch(&keeper, session))
            .map(|session| StoreAsk::Pr {
                session: session.id,
                followed: None,
            })
            .collect();
        self.write_the_prs(let_go, cx);
        let shown = self.shown_session();
        if self.forge.shown != shown {
            self.forge.shown = shown;
            keeper.shows(shown);
        }
        self.forge.keeper = Some(keeper);
    }

    fn follow_the_branch(&mut self, keeper: &Keeper, session: &TaskSession) -> bool {
        let id = session.id;
        let git = self.git_of(session).cloned();
        let told = self.forge.told.get(&id);
        let place = git.as_ref().filter(|_| !session.archived);
        let place = place.and_then(|git| place_in(git, session));
        if git.is_none() && (told.is_none() || !session.archived) {
            return false;
        }
        let ahead = git.as_ref().map_or(0, |git| git.snapshot.ahead);
        let named = session.pr.clone().filter(|_| place.is_some());
        let is_there = told.is_some_and(|told| told.place == place);
        let is_named = is_there && told.is_some_and(|told| told.named == named);
        let was_ahead = told.is_some_and(|told| told.ahead > 0);
        let is_let_go = !is_there && self.forge.looks_at(keeper, id, place.clone());
        if was_ahead && ahead == 0 && place.as_ref().is_some_and(|place| place.is_pushed) {
            keeper.pushed(id);
        }
        if let Some(pr) = named.clone().filter(|_| !is_named) {
            keeper.numbered(id, pr);
        }
        let told = Told {
            place,
            ahead,
            named,
        };
        self.forge.told.insert(id, told);
        is_let_go
    }

    pub(super) fn look_soon(&self, pr: &PrId, seconds: &[i64]) {
        if let Some(keeper) = &self.forge.keeper {
            keeper.soon(pr.clone(), seconds.to_vec());
        }
    }

    pub fn look_at_the_pr_again(&self, session: SessionId) {
        if let Some(keeper) = &self.forge.keeper {
            keeper.again(session);
        }
    }
}
