mod comments;
mod deeds;
mod drafts;
mod issues;
mod long;
mod mends;
mod talk;
mod told;
mod ways_in;

use std::collections::HashMap;
use std::sync::Arc;

use ade_core::forge::{Followed, Mending, Pr, PrId};
use ade_core::{BusEvent, BusRecv, SessionId, Store, StoreAsk, TaskSession, time};
use ade_forge::{Doors, Keeper, News, Place};
use ade_words as say;
use gpui_kit::{AppContext as _, Context, Task};

pub(crate) use self::comments::NotWritten;
pub use self::deeds::{PrDeed, Refusal};
pub use self::drafts::{Drafted, Drafting};
pub(crate) use self::drafts::{holds_a_key, issue_closed_by};
pub use self::issues::{SeenIssue, TakenIssue};
pub(crate) use self::talk::order_of;
pub use self::talk::{CheckLog, Heard};
use self::told::Told;
use super::{Change, Cockpit, GitView, HomeKey, PanelTab};
use crate::closed::Part;
use crate::forge::{PrLine, PrMood, PrStep, doors_of_this_mac, in_short};
use crate::tokens::waits;

const ORIGIN: &str = "origin/";

#[derive(Default)]
pub(super) struct Forge {
    keeper: Option<Keeper>,
    doors: Option<Arc<dyn Doors>>,
    followed: HashMap<SessionId, Arc<Followed>>,
    told: HashMap<SessionId, Told>,
    shown: Option<SessionId>,
    writing: Option<Task<()>>,
    announced: HashMap<SessionId, String>,
    talk: talk::Talk,
    deeds: deeds::Deeds,
    issues: issues::Issues,
    mends: HashMap<SessionId, Arc<Mending>>,
    ways_in: ways_in::WaysIn,
    is_on_a_stage: bool,
    left: Option<Task<()>>,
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
    pub(super) fn forget(&mut self, session: SessionId) {
        self.talk.forget(session);
        self.deeds.forget(session);
        self.issues.forget(session);
        self.mends.remove(&session);
    }

    fn knows(&self, session: SessionId, place: &Place) -> bool {
        let known = self.followed.get(&session);
        known.is_some_and(|known| known.repo == place.repo && known.branch == place.branch)
    }

    fn looks_at(&mut self, keeper: &Keeper, session: SessionId, place: Option<Place>) -> bool {
        let is_known = place.as_ref().is_some_and(|it| self.knows(session, it));
        keeper.looks_at(session, place);
        match self.followed.get(&session).filter(|_| is_known) {
            Some(known) => {
                match known.number {
                    Some(_) => keeper.remembers(session, Followed::clone(known)),
                    None => keeper.again(session),
                }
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

    pub(super) fn nobody_looks_at_the_prs(&mut self, cx: &Context<Self>) {
        self.forge.left = Some(cx.spawn(async move |this, cx| {
            cx.background_executor().timer(waits::NOBODY_LOOKS).await;
            this.update(cx, |this, _| {
                if let Some(keeper) = &this.forge.keeper {
                    keeper.window(false);
                }
            })
            .ok();
        }));
    }

    pub(super) fn somebody_looks_at_the_prs(&mut self, cx: &mut Context<Self>) {
        self.forge.left = None;
        if let Some(keeper) = &self.forge.keeper {
            keeper.window(true);
        }
        self.looks_for_a_way_in_again(cx);
    }

    pub(super) fn doors(&self) -> Option<Arc<dyn Doors>> {
        self.forge.doors.clone()
    }

    pub fn pr_of(&self, session: SessionId) -> Option<&Arc<Followed>> {
        self.forge.followed.get(&session)
    }

    pub(super) fn read_the_prs(&mut self, store: Arc<Store>, cx: &mut Context<Self>) {
        self.read_the_issues(Arc::clone(&store), cx);
        let read = cx.background_spawn(async move { store.prs() });
        cx.spawn(async move |this, cx| match read.await {
            Ok(prs) => {
                this.update(cx, |this, cx| {
                    for (session, followed) in prs {
                        if let Some(seen) = &followed.seen {
                            let head = seen.head.clone();
                            this.forge.announced.insert(session, head);
                        }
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

    pub(super) fn hear_prs(&mut self, batch: &[BusRecv], cx: &mut Context<Self>) {
        let mut asks = Vec::new();
        for message in batch {
            match message {
                BusRecv::Event(BusEvent::Forge(session, news)) => {
                    if news.is_none() && self.keeps_its_end(*session) {
                        continue;
                    }
                    self.forge.deeds.hears(*session, news.as_deref());
                    match news {
                        Some(news) => self.forge.followed.insert(*session, Arc::clone(news)),
                        None => self.forge.followed.remove(session),
                    };
                    asks.push(StoreAsk::Pr {
                        session: *session,
                        followed: news.as_ref().map(|news| Box::new(Followed::clone(news))),
                    });
                }
                BusRecv::Event(BusEvent::Mending(session, told)) => {
                    if told.as_ref().is_some_and(|told| in_short(told).is_some()) {
                        self.forge.announced.remove(session);
                    }
                    match told {
                        Some(told) => self.forge.mends.insert(*session, Arc::clone(told)),
                        None => self.forge.mends.remove(session),
                    };
                    cx.notify();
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
        self.weigh_the_prs(cx);
        self.look_after_the_issues(cx);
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

    pub(super) fn keep_up_with_the_prs(&mut self, cx: &mut Context<Self>) {
        self.follow_the_branches(cx);
        self.weigh_the_prs(cx);
        self.read_what_is_shown(cx);
    }

    fn follow_the_branches(&mut self, cx: &mut Context<Self>) {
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

    fn keeps_its_end(&self, session: SessionId) -> bool {
        let is_put_away = self.known_session(session).is_some_and(|it| it.archived);
        let followed = self.forge.followed.get(&session);
        let seen = followed.and_then(|followed| followed.seen.as_ref());
        is_put_away && seen.is_some_and(Pr::is_over)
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
        let now = Told {
            place: place.clone(),
            head: git.as_ref().and_then(|git| git.snapshot.head.clone()),
            ahead,
            named: named.clone(),
        };
        let is_a_push = now.is_a_push_after(told);
        let keeps_its_end = self.keeps_its_end(id);
        if keeps_its_end && !is_there {
            keeper.looks_at(id, None);
        }
        let is_let_go = !keeps_its_end && !is_there && self.forge.looks_at(keeper, id, place);
        if is_a_push {
            keeper.pushed(id);
            if let Some(head) = now.head.clone() {
                keeper.waits_for_new_checks(id, head);
            }
        }
        if let Some(pr) = named.filter(|_| !is_named) {
            keeper.numbered(id, pr);
        }
        self.forge.told.insert(id, now);
        is_let_go
    }

    fn mood_of(&self, session: &TaskSession) -> Option<PrMood> {
        let followed = self.forge.followed.get(&session.id)?;
        let git = self.git_of(session);
        let is_free = git.is_none_or(|git| git.files.is_empty() && git.under_way.is_none());
        let head = git.and_then(|git| git.snapshot.head.as_deref());
        let line = PrLine::of(followed, time::now())?;
        let is_told = is_free && self.queued_for(session.id) == 0;
        let is_about = git.is_none() || line.is_about(head);
        let mending = self.mending_of(session.id);
        let is_mended = mending.and_then(|mending| in_short(mending)).is_some();
        let mood = match is_mended {
            true => Some(PrMood::Goes),
            false => PrMood::told_by(followed),
        };
        mood.filter(|_| is_told && is_about)
    }

    fn weigh_the_prs(&mut self, cx: &mut Context<Self>) {
        if !Part::Links.is_open() {
            return;
        }
        let sessions = self.state.sessions().iter();
        let sessions = sessions.filter(|session| self.forge.followed.contains_key(&session.id));
        let moods = sessions.filter_map(|session| Some((session.id, self.mood_of(session)?)));
        let moods: HashMap<SessionId, PrMood> = moods.collect();
        for (session, mood) in &moods {
            let followed = self.forge.followed.get(session);
            let seen = followed.and_then(|followed| followed.seen.as_ref());
            let Some(head) = seen.map(|pr| pr.head.clone()) else {
                continue;
            };
            let is_told = self.forge.announced.get(session) == Some(&head);
            if *mood == PrMood::NeedsYou && !is_told {
                self.forge.announced.insert(*session, head);
                cx.emit(Change::PrNeedsYou(*session));
            }
        }
        self.state.moods = moods;
    }

    pub fn pr_told(&self, session: SessionId) -> Option<(PrMood, String)> {
        let mood = *self.state.moods.get(&session)?;
        let line = PrLine::of(self.forge.followed.get(&session)?, time::now())?;
        let mending = self.mending_of(session);
        let mended = mending.and_then(|mending| in_short(mending));
        Some((mood, mended.unwrap_or(line.line)))
    }

    pub fn way_to_the_pr(&self, session: SessionId) -> Option<&'static str> {
        let mood = self.state.moods.get(&session)?;
        let line = PrLine::of(self.forge.followed.get(&session)?, time::now())?;
        let way = match line.step? {
            PrStep::SeeWhatFailed => say::pr::see_what_failed(),
            PrStep::SeeComments => say::pr::see_the_comments(),
            PrStep::SeeConflicts => say::next::see_conflicts(),
            _ => return None,
        };
        (*mood == PrMood::NeedsYou).then_some(way)
    }

    pub fn open_what_waits(&mut self, session: SessionId, cx: &mut Context<Self>) {
        let known = self.state.session(session).cloned();
        let waits_there = known.is_some_and(|known| {
            let is_mine = HomeKey::of(&known) != HomeKey::NeedsYou;
            is_mine && self.way_to_the_pr(session).is_some()
        });
        self.open_session(session, cx);
        if waits_there {
            self.show_panel(PanelTab::Changes, cx);
        }
    }

    pub(super) fn name_the_pr(&self, session: SessionId, id: PrId) {
        if let Some(keeper) = &self.forge.keeper {
            keeper.numbered(session, id);
        }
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
