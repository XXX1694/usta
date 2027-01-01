use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender};
use std::time::{Duration, Instant};

use ade_core::Program;

use super::helper::Helper;
use super::wire::{Asked, Told};
use crate::live::{Feed, Pace, State, Wish};

const ASLEEP: Duration = Duration::from_secs(3600);
const WINDOW: Duration = Duration::from_secs(60);

pub(super) const CONNECTING: &str = "Connecting";
pub(super) const ASKS_FOR_ACCESS: &str = "Allow Usta to use the camera: to macOS the screen of an \
                                          iPhone on a cable is a camera";
pub(super) const LOOKING: &str = "Looking for the screen of the iPhone";
pub(super) const NO_ACCESS: &str = "macOS does not let Usta see the screen of the iPhone. Allow \
                                    the camera for Usta: System Settings, Privacy & Security, \
                                    Camera.";
pub(super) const NOT_SEEN: &str = "This Mac does not see the screen of the iPhone. Connect it \
                                   with a cable, unlock it and press Trust.";
pub(super) const DARK: &str = "The iPhone sends no picture. Unlock it, and close other programs \
                               that show its screen.";
pub(super) const STOPPED: &str = "The program that shows the screen of the iPhone stopped.";

#[derive(Debug)]
pub(super) enum Event {
    Wished(Wish),
    Again,
    Told { run: u32, told: Told },
    Shown { run: u32 },
    Ended { run: u32, why: String },
}

#[derive(Clone, Copy, Debug)]
pub(super) struct Patience {
    pub pauses: [Duration; 3],
    pub silence: Duration,
}

impl Default for Patience {
    fn default() -> Self {
        Self {
            pauses: [1, 3, 10].map(Duration::from_secs),
            silence: Duration::from_secs(30),
        }
    }
}

#[derive(Clone, Copy, Debug)]
enum Due {
    StartsAgain,
    GivesUp,
}

pub(super) struct Phone {
    pub helper: Program,
    pub udid: String,
    pub name: String,
}

pub(super) struct Keeper {
    phone: Phone,
    feed: Feed,
    tell: Sender<Event>,
    patience: Patience,
    helper: Option<Helper>,
    run: u32,
    wish: Wish,
    falls: Vec<Instant>,
    due: Option<(Instant, Due)>,
}

pub(super) fn forwards(feed: &Feed, tell: &Sender<Event>) {
    let mut known = Wish::default();
    loop {
        let wish = feed.rest(known, ASLEEP);
        if wish != known && tell.send(Event::Wished(wish)).is_err() || wish.closed {
            return;
        }
        known = wish;
    }
}

fn is_seen(pace: Pace) -> bool {
    pace != Pace::Paused
}

impl Keeper {
    pub(super) fn of(phone: Phone, feed: Feed, tell: Sender<Event>, patience: Patience) -> Self {
        Self {
            phone,
            feed,
            tell,
            patience,
            helper: None,
            run: 0,
            wish: Wish::default(),
            falls: Vec::new(),
            due: None,
        }
    }

    pub(super) fn keeps(mut self, events: &Receiver<Event>) {
        while !self.feed.is_over() {
            let heard = match self.due {
                Some((at, _)) => events.recv_timeout(at.saturating_duration_since(Instant::now())),
                None => events.recv().map_err(|_| RecvTimeoutError::Disconnected),
            };
            match heard {
                Ok(Event::Wished(wish)) if wish.closed => return,
                Ok(event) => self.heard(event),
                Err(RecvTimeoutError::Timeout) => self.waited(),
                Err(RecvTimeoutError::Disconnected) => return,
            }
        }
    }

    fn heard(&mut self, event: Event) {
        match event {
            Event::Wished(wish) => self.wished(wish),
            Event::Again => self.asks(Asked::Again),
            Event::Told { run, told } if run == self.run => self.told(told),
            Event::Shown { run } if run == self.run => self.due = None,
            Event::Ended { run, why } if run == self.run => self.fell(&why),
            _ => {}
        }
    }

    fn wished(&mut self, wish: Wish) {
        let before = std::mem::replace(&mut self.wish, wish);
        if wish.restarts != before.restarts {
            self.stops();
            self.falls.clear();
        } else if wish.pace == before.pace {
            return;
        }
        match (is_seen(wish.pace), &self.helper) {
            (false, _) => {
                self.due = None;
                self.asks(Asked::Pace(Pace::Paused));
            }
            (true, None) if self.due.is_some() => {}
            (true, None) => self.starts(),
            (true, Some(_)) => {
                if !is_seen(before.pace) {
                    self.connects();
                }
                self.asks(Asked::Pace(wish.pace));
            }
        }
    }

    fn asks(&mut self, asked: Asked) {
        if let Some(helper) = &mut self.helper {
            helper.ask(asked);
        }
    }

    fn connects(&mut self) {
        self.feed.say(State::Starting(CONNECTING.to_owned()));
        self.due = Some((Instant::now() + self.patience.silence, Due::GivesUp));
    }

    fn starts(&mut self) {
        self.run += 1;
        self.connects();
        let words = [self.phone.udid.as_str(), self.phone.name.as_str()];
        let ways = (self.feed.clone(), self.tell.clone());
        match Helper::start(&self.phone.helper, &words, self.run, ways) {
            Ok(mut helper) => {
                helper.ask(Asked::Pace(self.wish.pace));
                self.helper = Some(helper);
            }
            Err(error) => self.fell(&error.to_string()),
        }
    }

    fn stops(&mut self) {
        self.run += 1;
        self.due = None;
        self.helper = None;
    }

    fn waited(&mut self) {
        match self.due.take() {
            Some((_, Due::StartsAgain)) if is_seen(self.wish.pace) => self.starts(),
            Some((_, Due::GivesUp)) => self.fell("it did not answer in time"),
            _ => {}
        }
    }

    fn lost(&self, why: &str, retrying: bool) {
        self.feed.say(State::Lost {
            why: why.to_owned(),
            retrying,
        });
    }

    fn told(&mut self, told: Told) {
        match told {
            Told::Asks => {
                self.due = None;
                self.feed.say(State::Starting(ASKS_FOR_ACCESS.to_owned()));
            }
            Told::Seeks => self.feed.say(State::Starting(LOOKING.to_owned())),
            Told::Unseen => {
                self.due = None;
                self.lost(NOT_SEEN, true);
            }
            Told::Dark => {
                self.due = None;
                self.lost(DARK, true);
            }
            Told::Refused => {
                self.stops();
                self.lost(NO_ACCESS, false);
            }
            Told::Note(note) => tracing::debug!(note, "the helper of the iPhone looked around"),
            Told::Broken(why) => self.fell(&why),
            Told::Shot(_) => {}
        }
    }

    fn fell(&mut self, why: &str) {
        self.stops();
        let now = Instant::now();
        self.falls.retain(|fall| now.duration_since(*fall) < WINDOW);
        let pause = self.patience.pauses.get(self.falls.len()).copied();
        self.falls.push(now);
        tracing::warn!(
            why,
            count = self.falls.len(),
            "the helper of the iPhone stopped"
        );
        self.lost(STOPPED, pause.is_some());
        if let Some(pause) = pause.filter(|_| is_seen(self.wish.pace)) {
            self.due = Some((now + pause, Due::StartsAgain));
        }
    }
}
