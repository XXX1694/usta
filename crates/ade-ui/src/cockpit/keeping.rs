use std::collections::HashSet;
use std::rc::Rc;
use std::time::Duration;

use ade_bridge::Recalls;
use ade_core::{BusEvent, Held, StoreError, StoreTrouble};
use ade_words as say;
use gpui_kit::{App, AppContext as _, Context, Task};
use tokio::sync::watch;

use super::stumble::Stumble;
use super::{CenterView, Change, Cockpit, Trouble};
use crate::fault::{
    Fault, about_a_hurt_history, about_a_stray, about_deafness, about_history, about_outage,
};
use crate::place::{self, Stray};
use crate::prefs;
use crate::storage::{Opening, Shut};

const TRIES_EVERY: Duration = Duration::from_secs(5);
pub(super) const LASTS: Duration = Duration::from_secs(3);

pub type Door = Rc<dyn Fn(Opening, &mut App)>;

pub(super) struct Keeping {
    shut: Option<Shut>,
    door: Option<Door>,
    opening: bool,
    wants_anew: bool,
    outage: Option<StoreTrouble>,
    is_hurt: bool,
    recorder: Option<watch::Receiver<Option<StoreTrouble>>>,
    pub(super) deaf: Option<String>,
    pub(super) stumble: Stumble,
    pub(super) recalls: Option<Recalls>,
    stray: Option<Stray>,
    pub(super) put_away: HashSet<&'static str>,
    pub(super) _missed: Task<()>,
    pub(super) _lost: Task<()>,
    pub(super) _host: Task<()>,
    _follows: Task<()>,
    _tries: Task<()>,
}

impl Default for Keeping {
    fn default() -> Self {
        Self {
            shut: None,
            door: None,
            opening: false,
            wants_anew: false,
            outage: None,
            is_hurt: false,
            recorder: None,
            deaf: None,
            stumble: Stumble::default(),
            recalls: None,
            stray: None,
            put_away: HashSet::new(),
            _missed: Task::ready(()),
            _lost: Task::ready(()),
            _host: Task::ready(()),
            _follows: Task::ready(()),
            _tries: Task::ready(()),
        }
    }
}

impl Cockpit {
    pub fn history_is_shut(&mut self, shut: Shut, door: Door, cx: &mut Context<Self>) {
        let may_pass = shut.trouble.may_pass();
        self.keeping.shut = Some(shut);
        self.keeping.door = Some(door);
        self.keeping.opening = false;
        if std::mem::take(&mut self.keeping.wants_anew) {
            self.open_history(Opening::Anew, cx);
            cx.notify();
            return;
        }
        self.keeping._tries = if may_pass {
            cx.spawn(async move |this, cx| {
                cx.background_executor().timer(TRIES_EVERY).await;
                this.update(cx, |this, cx| this.open_history(Opening::Again, cx))
                    .ok();
            })
        } else {
            Task::ready(())
        };
        cx.notify();
    }

    pub fn history_opens(
        &mut self,
        mut outage: watch::Receiver<Option<StoreTrouble>>,
        door: Door,
        cx: &mut Context<Self>,
    ) {
        self.keeping.shut = None;
        self.keeping.door = Some(door);
        self.keeping.opening = false;
        self.keeping.wants_anew = false;
        self.keeping._tries = Task::ready(());
        self.keeping.recorder = Some(outage.clone());
        self.keeping._follows = cx.spawn(async move |this, cx| {
            while outage.changed().await.is_ok() {
                if outage.borrow().is_some() {
                    cx.background_executor().timer(LASTS).await;
                }
                let told = *outage.borrow_and_update();
                let heard = this.update(cx, |this, cx| {
                    this.keeping.outage = told;
                    cx.notify();
                });
                if heard.is_err() {
                    return;
                }
            }
        });
        cx.notify();
    }

    pub fn open_history(&mut self, opening: Opening, cx: &mut Context<Self>) {
        if self.keeping.opening {
            self.keeping.wants_anew |= opening == Opening::Anew;
            return;
        }
        let Some(door) = self.keeping.door.clone() else {
            return;
        };
        self.keeping.opening = true;
        cx.defer(move |cx| door(opening, cx));
    }

    pub(crate) fn all_held(&self) -> Held {
        let projects = self.state.projects().iter().cloned();
        let sessions = self.state.sessions().iter().cloned();
        let events = projects
            .map(BusEvent::Project)
            .chain(sessions.map(BusEvent::Session))
            .chain(self.told_here());
        Held {
            events: events.collect(),
            ..Held::default()
        }
    }

    pub(super) fn can_be_read_again(&self) -> bool {
        self.keeping.outage.is_none() && !self.keeping.is_hurt
    }

    fn told_here(&self) -> impl Iterator<Item = BusEvent> + '_ {
        let sessions = self.state.sessions().iter();
        sessions
            .filter_map(|session| self.state.timeline(session.id))
            .flat_map(|timeline| timeline.told_events().cloned())
            .map(BusEvent::Trace)
    }

    pub(crate) fn history_was_changed(&mut self, cx: &mut Context<Self>) {
        self.keeping.opening = false;
        let recorder = self.keeping.recorder.as_ref();
        self.keeping.outage = recorder.and_then(|recorder| *recorder.borrow());
        self.keeping.is_hurt = false;
        self.pages.forget_all();
        self.refresh_earlier(cx);
        cx.emit(Change::HistoryRenewed);
        cx.notify();
    }

    pub(crate) fn history_stays_as_it_is(&mut self, why: StoreTrouble, cx: &mut Context<Self>) {
        self.keeping.opening = false;
        let advice = match why {
            StoreTrouble::Full => say::cockpit::free_some_space_on(),
            StoreTrouble::Closed => say::cockpit::usta_may_not_write(),
            _ => say::cockpit::old_one_stays_in(),
        };
        self.report(
            Trouble::new(
                "history-anew",
                say::cockpit::new_history_could_not(),
                advice,
            ),
            cx,
        );
        cx.notify();
    }

    pub(super) fn store_failed(
        &mut self,
        error: &StoreError,
        told: Trouble,
        cx: &mut Context<Self>,
    ) {
        tracing::warn!(%error, "the store failed");
        if error.is_damage_of_the_file() {
            self.keeping.is_hurt = true;
            cx.notify();
        } else if self.keeping.outage.is_none() {
            self.report(told, cx);
        }
    }

    pub fn fault_of_history(&self) -> Option<Fault> {
        self.keeping.shut.as_ref().map(about_history)
    }

    pub fn fault_of_saving(&self) -> Option<Fault> {
        let hurt = self.keeping.is_hurt.then(about_a_hurt_history);
        self.keeping.outage.map(about_outage).or(hurt)
    }

    pub fn fault_of_the_app(&self, cx: &App) -> Option<Fault> {
        if self.keeping.shut.is_some() {
            return None;
        }
        let deaf = self.keeping.deaf.as_deref().map(about_deafness);
        let deaf = deaf.or_else(|| self.keeping.stumble.fault());
        let stray = self.keeping.stray.as_ref().map(about_a_stray);
        self.fault_of_saving()
            .into_iter()
            .chain(self.keeping.stumble.misled())
            .chain(self.keeping.stumble.unguarded())
            .chain(deaf)
            .chain(prefs::fault(cx).filter(|_| self.view != CenterView::Settings))
            .chain(stray)
            .find(|fault| !self.keeping.put_away.contains(&fault.name))
    }

    pub fn look_where_usta_stands(&mut self, cx: &mut Context<Self>) {
        let looked = cx.background_spawn(async { place::strays() });
        cx.spawn(async move |this, cx| {
            let stray = looked.await;
            this.update(cx, |this, cx| {
                this.keeping.stray = stray;
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    pub(crate) fn put_away(&mut self, name: &'static str, cx: &mut Context<Self>) {
        self.keeping.put_away.insert(name);
        cx.notify();
    }

    pub(crate) fn stands_alone(&self) -> bool {
        self.keeping.shut.is_some() || self.shows_the_arrival()
    }
}
