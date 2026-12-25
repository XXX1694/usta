use ade_bridge::{Address, Falls, Unguarded};
use ade_words as say;
use chrono::{DateTime, Local, Utc};
use gpui_kit::{AppContext as _, Context, Task};
use tokio::sync::watch;

use super::Cockpit;
use super::keeping::LASTS;
use crate::fault::{
    Fault, MISLED, ONE_UNHEARD, STUMBLE, UNGUARDED, about_a_changed_address, about_a_stumble,
    about_one_unheard, about_unguarded_time,
};

pub(super) struct Stumble {
    series: u32,
    said: Option<String>,
    is_misled: bool,
    misses_a_session: bool,
    was_misled: bool,
    unguarded: Vec<Unguarded>,
    seen_until: Option<DateTime<Utc>>,
    _follows: Task<()>,
}

impl Default for Stumble {
    fn default() -> Self {
        Self {
            series: 0,
            said: None,
            is_misled: false,
            misses_a_session: false,
            was_misled: false,
            unguarded: Vec::new(),
            seen_until: None,
            _follows: Task::ready(()),
        }
    }
}

impl Stumble {
    pub(super) fn fault(&self) -> Option<Fault> {
        let said = self.said.as_deref()?;
        Some(match self.misses_a_session {
            true => about_one_unheard(said),
            false => about_a_stumble(said),
        })
    }

    pub(super) fn misled(&self) -> Option<Fault> {
        self.is_misled.then(about_a_changed_address)
    }

    pub(super) fn unguarded(&self) -> Option<Fault> {
        let is_new = |rest: &&Unguarded| self.seen_until.is_none_or(|seen| rest.until > seen);
        let new: Vec<&Unguarded> = self.unguarded.iter().filter(is_new).collect();
        let (last, before) = new.split_last()?;
        Some(about_unguarded_time(when(last, before.len())))
    }
}

fn when(last: &Unguarded, before: usize) -> impl Fn() -> String + Send + Sync + 'static {
    let clock = |at: DateTime<Utc>| at.with_timezone(&Local).format("%H:%M").to_string();
    let (from, until) = (clock(last.from), clock(last.until));
    move || {
        let last = say::fault::from_until(&from, &until);
        match before {
            0 => last,
            before => say::fault::and_before(last, before),
        }
    }
}

impl Cockpit {
    pub fn hears_nothing(&mut self, said: String, cx: &mut Context<Self>) {
        self.keeping.deaf = Some(said);
        cx.notify();
    }

    pub fn hears(&mut self, mut falls: watch::Receiver<Falls>, cx: &mut Context<Self>) {
        self.keeping.deaf = None;
        self.keeping.stumble._follows = cx.spawn(async move |this, cx| {
            while falls.changed().await.is_ok() {
                let is_silent = |falls: &Falls| falls.is_deaf() || falls.misses_a_session();
                if is_silent(&falls.borrow()) {
                    cx.background_executor().timer(LASTS).await;
                }
                let told = falls.borrow_and_update().clone();
                if this
                    .update(cx, |this, cx| this.learn_of_a_fall(&told, cx))
                    .is_err()
                {
                    return;
                }
            }
        });
        cx.notify();
    }

    pub fn lets_agents_in(&mut self, address: Address, cx: &mut Context<Self>) {
        let announced = cx.background_spawn(async move { address.announce() });
        cx.spawn(async move |this, cx| {
            if let Err(error) = announced.await {
                tracing::error!(%error, "the agents cannot learn where Usta is");
                this.update(cx, |this, cx| this.hears_nothing(error.to_string(), cx))
                    .ok();
            }
        })
        .detach();
    }

    fn learn_of_a_fall(&mut self, told: &Falls, cx: &mut Context<Self>) {
        self.keeping.stumble.misses_a_session = told.misses_a_session();
        let is_misled_anew = told.is_misled() && !self.keeping.stumble.was_misled;
        self.keeping.stumble.was_misled = told.is_misled();
        if is_misled_anew {
            self.keeping.stumble.is_misled = true;
            self.keeping.put_away.remove(MISLED);
        }
        if self.keeping.stumble.unguarded != told.unguarded() {
            if self.keeping.put_away.remove(UNGUARDED) {
                let seen = self.keeping.stumble.unguarded.last();
                self.keeping.stumble.seen_until = seen.map(|rest| rest.until);
            }
            self.keeping.stumble.unguarded = told.unguarded().to_vec();
        }
        self.keeping.deaf = told.is_deaf().then(|| told.said().to_owned());
        let is_another = self.keeping.stumble.series != told.series();
        self.keeping.stumble.series = told.series();
        if is_another && told.series() > 0 {
            self.keeping.stumble.said = Some(told.said().to_owned());
            self.keeping.put_away.remove(STUMBLE);
            self.keeping.put_away.remove(ONE_UNHEARD);
        }
        cx.notify();
    }
}
