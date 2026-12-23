use std::collections::HashSet;
use std::rc::Rc;
use std::time::Duration;

use ade_core::StoreTrouble;
use gpui_kit::{App, Context, Task};
use tokio::sync::watch;

use super::{CenterView, Cockpit};
use crate::fault::{Fault, about_history, about_outage};
use crate::prefs;
use crate::storage::{Opening, Shut};

const TRIES_EVERY: Duration = Duration::from_secs(5);
const LASTS: Duration = Duration::from_secs(3);

pub type Door = Rc<dyn Fn(Opening, &mut App)>;

pub(super) struct Keeping {
    shut: Option<Shut>,
    door: Option<Door>,
    opening: bool,
    outage: Option<StoreTrouble>,
    put_away: HashSet<&'static str>,
    _follows: Task<()>,
    _tries: Task<()>,
}

impl Default for Keeping {
    fn default() -> Self {
        Self {
            shut: None,
            door: None,
            opening: false,
            outage: None,
            put_away: HashSet::new(),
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
        cx: &mut Context<Self>,
    ) {
        self.keeping.shut = None;
        self.keeping.door = None;
        self.keeping.opening = false;
        self.keeping._tries = Task::ready(());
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
        let Some(door) = self.keeping.door.clone().filter(|_| !self.keeping.opening) else {
            return;
        };
        self.keeping.opening = true;
        cx.defer(move |cx| door(opening, cx));
    }

    pub fn fault_of_history(&self) -> Option<Fault> {
        self.keeping.shut.as_ref().map(about_history)
    }

    pub fn fault_of_saving(&self) -> Option<Fault> {
        self.keeping.outage.map(about_outage)
    }

    pub fn fault_of_the_app(&self, cx: &App) -> Option<Fault> {
        if self.keeping.shut.is_some() {
            return None;
        }
        self.fault_of_saving()
            .into_iter()
            .chain(prefs::fault(cx).filter(|_| self.view != CenterView::Settings))
            .find(|fault| !self.keeping.put_away.contains(&fault.name))
    }

    pub(crate) fn put_away(&mut self, name: &'static str, cx: &mut Context<Self>) {
        self.keeping.put_away.insert(name);
        cx.notify();
    }

    pub(crate) fn stands_alone(&self) -> bool {
        self.keeping.shut.is_some() || self.shows_the_arrival()
    }
}
