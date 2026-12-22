use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender, channel};
use std::thread;
use std::time::{Duration, Instant};

use super::luck::Luck;
use super::way::{Backstage, End, Event, Grasped, Power, Stage, Turns, Way};
use crate::live::{Feed, Grip, Live, Pace, Source, State, Wish};

const THREAD: &str = "usta-simulator";
const WISHES: &str = "usta-simulator-wishes";
const ASLEEP: Duration = Duration::from_secs(3600);
const A_HELPER_TELLS_ITSELF: u32 = 5;
const CONNECTING: &str = "Connecting to the simulator";
const BOOTING: &str = "The simulator is starting";
const SHUT_DOWN: &str = "The simulator was shut down.";
const DELETED: &str = "The simulator was deleted.";
const NO_ANSWER: &str = "it did not answer";
const NO_PICTURE: &str = "it gave no picture";

#[derive(Clone, Copy, Debug)]
pub(super) struct Patience {
    pub answer: Duration,
    pub picture: Duration,
    pub look_again: Duration,
    pub last_way: Duration,
}

impl Default for Patience {
    fn default() -> Self {
        Self {
            answer: Duration::from_secs(10),
            picture: Duration::from_secs(40),
            look_again: Duration::from_secs(2),
            last_way: Duration::from_secs(5),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Phase {
    Resting,
    Answering(Instant),
    Drawing(Instant),
    Running,
    Pausing(Instant),
    Off(Instant),
}

struct Supervisor<B> {
    backstage: B,
    feed: Feed,
    grasped: Grasped,
    turns: Turns,
    tell: Sender<Event>,
    patience: Patience,
    ways: Vec<(Way, Grip)>,
    way: usize,
    run: u32,
    wish: Wish,
    phase: Phase,
    luck: Luck,
    is_lost: bool,
}

pub(super) fn open(
    model: &str,
    turns: Turns,
    patience: Patience,
    backstage: impl Backstage + 'static,
) -> Live {
    let ways = backstage.ways();
    let source = ways.first().map_or_else(
        || Source::best("", Grip::default()),
        |(way, grip)| source_of(*way, grip.clone(), None),
    );
    let grasped = Grasped::default();
    let hand = grasped.clone();
    let (live, feed) = Live::open(model, source, move |act, feed| hand.carry(act, feed));
    let (tell, events) = channel();
    let wishing = (feed.clone(), tell.clone());
    let supervisor = Supervisor {
        backstage,
        wish: feed.wish(),
        feed,
        grasped,
        turns,
        tell,
        patience,
        ways,
        way: 0,
        run: 0,
        phase: Phase::Resting,
        luck: Luck::default(),
        is_lost: false,
    };
    named(WISHES, move || forward(&wishing.0, &wishing.1));
    named(THREAD, move || supervisor.run(&events));
    live
}

fn source_of(way: Way, grip: Grip, why: Option<&str>) -> Source {
    match why {
        Some(why) => Source::instead(way.name(), why, grip).until_a_restart(),
        None => Source::best(way.name(), grip),
    }
}

fn named(name: &str, work: impl FnOnce() + Send + 'static) {
    if let Err(error) = thread::Builder::new().name(name.to_owned()).spawn(work) {
        tracing::error!(%error, name, "a live simulator has no thread");
    }
}

fn forward(feed: &Feed, tell: &Sender<Event>) {
    let mut known = Wish::default();
    loop {
        let wish = feed.rest(known, ASLEEP);
        if wish != known && tell.send(Event::Wished(wish)).is_err() || wish.closed {
            return;
        }
        known = wish;
    }
}

impl<B: Backstage> Supervisor<B> {
    fn run(mut self, events: &Receiver<Event>) {
        loop {
            let heard = match self.deadline() {
                Some(at) => events.recv_timeout(at.saturating_duration_since(Instant::now())),
                None => events.recv().map_err(|_| RecvTimeoutError::Disconnected),
            };
            match heard {
                Ok(Event::Wished(wish)) if wish.closed => break,
                Ok(event) => self.heard(event),
                Err(RecvTimeoutError::Timeout) => self.waited_long_enough(),
                Err(RecvTimeoutError::Disconnected) => break,
            }
            if self.feed.is_over() {
                break;
            }
        }
        self.grasped.drop_it();
    }

    fn deadline(&self) -> Option<Instant> {
        match self.phase {
            Phase::Resting | Phase::Running => None,
            Phase::Answering(at) | Phase::Drawing(at) | Phase::Pausing(at) | Phase::Off(at) => {
                Some(at)
            }
        }
    }

    fn heard(&mut self, event: Event) {
        match event {
            Event::Wished(wish) => self.wished(wish),
            Event::Power { run, power } if run == self.run => self.powered(power),
            Event::Shown { run } if run == self.run => {
                self.phase = Phase::Running;
                self.is_lost = false;
                self.grasped.lift_what_was_lost();
            }
            Event::Ended { run, end } if run == self.run => self.ended(end),
            _ => {}
        }
    }

    fn wished(&mut self, wish: Wish) {
        let before = std::mem::replace(&mut self.wish, wish);
        if wish.restarts != before.restarts {
            self.stop();
            self.begin_again();
            return;
        }
        if wish.pace == before.pace {
            return;
        }
        match self.phase {
            Phase::Resting if wish.pace != Pace::Paused => self.start(),
            Phase::Resting | Phase::Pausing(_) => {}
            _ => {
                if let Err(error) = self.grasped.pace(wish.pace) {
                    self.ended(End::Broke(error.to_string()));
                }
            }
        }
    }

    fn begin_again(&mut self) {
        self.luck = Luck::default();
        self.way = 0;
        self.is_lost = false;
        self.work_through(None);
        self.start();
    }

    fn work_through(&self, why: Option<&str>) {
        if let Some((way, grip)) = self.ways.get(self.way) {
            self.feed.work_through(source_of(*way, grip.clone(), why));
        }
    }

    fn start(&mut self) {
        if self.wish.pace == Pace::Paused {
            self.phase = Phase::Resting;
            return;
        }
        let Some((way, _)) = self.ways.get(self.way) else {
            self.feed.say(State::Closed(NO_ANSWER.to_owned()));
            return;
        };
        self.run += 1;
        let stage = Stage {
            feed: self.feed.clone(),
            turns: self.turns.clone(),
            tell: self.tell.clone(),
            run: self.run,
        };
        self.phase = Phase::Answering(Instant::now() + self.patience.answer);
        if !self.is_lost {
            self.feed.say(State::Starting(CONNECTING.to_owned()));
        }
        match self.backstage.start(*way, self.wish.pace, stage) {
            Ok(running) => self.grasped.hold(running),
            Err(end) => self.ended(end),
        }
    }

    fn stop(&mut self) {
        self.run += 1;
        self.grasped.drop_it();
        self.phase = Phase::Resting;
    }

    fn powered(&mut self, power: Power) {
        match power {
            Power::On if matches!(self.phase, Phase::Answering(_) | Phase::Off(_)) => {
                self.phase = Phase::Drawing(Instant::now() + self.patience.picture);
            }
            Power::On => {}
            Power::Starting => {
                self.feed.say(State::Starting(BOOTING.to_owned()));
                self.phase = Phase::Drawing(Instant::now() + self.patience.picture);
            }
            Power::Off => self.is_off(),
            Power::Gone => self.feed.say(State::Closed(DELETED.to_owned())),
        }
    }

    fn lost(&mut self, why: &str) {
        self.is_lost = true;
        self.feed.say(State::Lost {
            why: why.to_owned(),
            retrying: true,
        });
    }

    fn is_off(&mut self) {
        self.lost(SHUT_DOWN);
        self.look_again_later();
    }

    fn look_again_later(&mut self) {
        let mut pause = self.patience.look_again;
        if self.grasped.is_held() {
            pause *= A_HELPER_TELLS_ITSELF;
        }
        self.phase = Phase::Off(Instant::now() + pause);
    }

    fn waited_long_enough(&mut self) {
        if self.wish.pace == Pace::Paused {
            self.stop();
            return;
        }
        match self.phase {
            Phase::Answering(_) => self.ended(End::Broke(NO_ANSWER.to_owned())),
            Phase::Drawing(_) => self.ended(End::Broke(NO_PICTURE.to_owned())),
            Phase::Pausing(_) => self.start(),
            Phase::Off(_) => self.look_whether_it_is_on(),
            Phase::Resting | Phase::Running => {}
        }
    }

    fn look_whether_it_is_on(&mut self) {
        match self.backstage.power() {
            Power::On => {
                self.stop();
                self.begin_again();
            }
            Power::Starting | Power::Off => self.look_again_later(),
            Power::Gone => self.feed.say(State::Closed(DELETED.to_owned())),
        }
    }

    fn ended(&mut self, end: End) {
        self.stop();
        match (self.backstage.power(), end) {
            (Power::Gone, _) => self.feed.say(State::Closed(DELETED.to_owned())),
            (_, End::Unfit(why)) => self.go_another_way(&why),
            (Power::Off | Power::Starting, _) => self.is_off(),
            (Power::On, End::Broke(why)) => self.try_again(&why),
        }
    }

    fn try_again(&mut self, why: &str) {
        self.lost(&sentence(self.name(), why));
        if self.wish.pace == Pace::Paused {
            return;
        }
        match self.luck.fell(Instant::now()) {
            Some(pause) => self.phase = Phase::Pausing(Instant::now() + pause),
            None => {
                let why = format!(
                    "it stopped {} times in a minute, at last because {why}",
                    self.luck.falls()
                );
                self.go_another_way(&why);
            }
        }
    }

    fn go_another_way(&mut self, why: &str) {
        let why = sentence(self.name(), why);
        tracing::warn!(why, "a live simulator changes its way");
        self.lost(&why);
        if self.way + 1 < self.ways.len() {
            self.way += 1;
            self.luck = Luck::default();
            self.work_through(Some(&why));
            self.start();
        } else {
            self.phase = Phase::Pausing(Instant::now() + self.patience.last_way);
        }
    }

    fn name(&self) -> &'static str {
        self.ways.get(self.way).map_or("", |(way, _)| way.name())
    }
}

fn sentence(name: &str, why: &str) -> String {
    format!("{name} does not work: {}.", why.trim_end_matches('.'))
}
