use std::collections::VecDeque;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::thread;
use std::time::{Duration, Instant};

use super::source::{self, Patience};
use super::way::{Backstage, End, Power, Running, Stage, Turns, Way};
use crate::error::DeviceError;
use crate::live::{Act, Grip, Live, Memory, Pace, Phase, Picture, Place, State, Touch};

const QUICK: Patience = Patience {
    answer: Duration::from_millis(150),
    picture: Duration::from_millis(150),
    look_again: Duration::from_millis(20),
    last_way: Duration::from_millis(20),
};

#[derive(Clone, Debug, PartialEq)]
enum Note {
    Started(Way),
    Paced(Pace),
    Carried(Act),
    Stopped,
}

#[derive(Clone, Copy, Debug)]
enum Play {
    Shows,
    Breaks,
    Misfits,
    Hangs,
}

struct Script {
    plays: VecDeque<Play>,
    power: Power,
    notes: Vec<Note>,
    stage: Option<Stage>,
}

#[derive(Clone)]
struct Theatre(Arc<Mutex<Script>>);

struct Actor(Theatre);

impl Theatre {
    fn with(plays: &[Play]) -> Self {
        Self(Arc::new(Mutex::new(Script {
            plays: plays.iter().copied().collect(),
            power: Power::On,
            notes: Vec::new(),
            stage: None,
        })))
    }

    fn script(&self) -> MutexGuard<'_, Script> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn open(&self) -> Live {
        source::open("A phone", Turns::default(), QUICK, self.clone())
    }

    fn started(&self) -> Vec<Way> {
        let script = self.script();
        let ways = script.notes.iter().filter_map(|note| match note {
            Note::Started(way) => Some(*way),
            _ => None,
        });
        ways.collect()
    }

    fn carried(&self) -> Vec<Phase> {
        let script = self.script();
        let phases = script.notes.iter().filter_map(|note| match note {
            Note::Carried(Act::Touch(touch)) => Some(touch.phase),
            _ => None,
        });
        phases.collect()
    }

    fn breaks(&self) {
        let stage = self.script().stage.clone();
        if let Some(stage) = stage {
            stage.ended(End::Broke("it was killed".to_owned()));
        }
    }

    fn has(&self, note: &Note) -> bool {
        self.script().notes.contains(note)
    }
}

impl Backstage for Theatre {
    fn ways(&self) -> Vec<(Way, Grip)> {
        let grip = |fingers| Grip {
            fingers,
            ..Grip::default()
        };
        vec![
            (Way::Own, grip(2)),
            (Way::Stream, grip(1)),
            (Way::Shots, grip(0)),
        ]
    }

    fn start(&mut self, way: Way, _: Pace, stage: Stage) -> Result<Box<dyn Running>, End> {
        let mut script = self.script();
        script.notes.push(Note::Started(way));
        let play = script.plays.pop_front().unwrap_or(Play::Shows);
        script.stage = Some(stage.clone());
        match play {
            Play::Shows => {
                stage.power(Power::On);
                if let Some(picture) = picture() {
                    stage.feed.show(picture);
                }
                stage.shown();
            }
            Play::Breaks => return Err(End::Broke("it broke".to_owned())),
            Play::Misfits => return Err(End::Unfit("this Xcode has no SimScreen".to_owned())),
            Play::Hangs => {}
        }
        Ok(Box::new(Actor(self.clone())))
    }

    fn power(&mut self) -> Power {
        self.script().power
    }
}

impl Running for Actor {
    fn pace(&mut self, pace: Pace) -> Result<(), DeviceError> {
        self.0.script().notes.push(Note::Paced(pace));
        Ok(())
    }

    fn carry(&mut self, act: Act) -> Result<(), DeviceError> {
        self.0.script().notes.push(Note::Carried(act));
        Ok(())
    }

    fn stop(self: Box<Self>) {
        self.0.script().notes.push(Note::Stopped);
    }
}

fn picture() -> Option<Picture> {
    let memory = Memory::blank(64).ok()?;
    Picture::rgba(Arc::new(memory), (4, 4), 16).ok()
}

fn state(live: &Live) -> State {
    live.status().borrow().state.clone()
}

fn wait_for(what: &str, done: impl Fn() -> bool) {
    let deadline = Instant::now() + Duration::from_secs(8);
    while !done() {
        assert!(Instant::now() < deadline, "timed out waiting for {what}");
        thread::sleep(Duration::from_millis(2));
    }
}

fn touch(phase: Phase) -> Act {
    Act::Touch(Touch::one(phase, Place::MIDDLE))
}

#[test]
fn nothing_runs_until_somebody_looks_and_everything_stops_when_closed() {
    let theatre = Theatre::with(&[]);
    let live = theatre.open();
    thread::sleep(Duration::from_millis(30));
    assert_eq!(theatre.started(), []);
    assert!(matches!(state(&live), State::Starting(_)));

    live.pace(Pace::Full);
    wait_for("the picture", || state(&live) == State::Live);
    let source = live.status().borrow().source.clone();
    assert_eq!(source.name, Way::Own.name());
    assert_eq!(source.not_the_best, None);

    live.pace(Pace::Paused);
    wait_for("the rest", || theatre.has(&Note::Paced(Pace::Paused)));
    live.pace(Pace::Low);
    wait_for("the low pace", || theatre.has(&Note::Paced(Pace::Low)));
    assert_eq!(theatre.started().len(), 1);

    live.close();
    wait_for("the end", || theatre.has(&Note::Stopped));
    assert!(matches!(state(&live), State::Closed(_)));
}

#[test]
fn a_helper_that_keeps_falling_is_replaced_and_a_restart_goes_back_to_the_best() {
    let theatre = Theatre::with(&[Play::Breaks; 4]);
    let live = theatre.open();
    live.pace(Pace::Full);
    wait_for("the fallback", || state(&live) == State::Live);

    let mut expected = vec![Way::Own; 4];
    expected.push(Way::Stream);
    assert_eq!(theatre.started(), expected);
    let source = live.status().borrow().source.clone();
    assert_eq!(source.name, Way::Stream.name());
    assert_eq!(source.grip.fingers, 1);
    let why = source.not_the_best.unwrap_or_default();
    assert!(
        why.contains("stopped 4 times") && why.contains("it broke"),
        "{why}"
    );

    live.restart();
    wait_for("the best way", || theatre.started().len() == 6);
    wait_for("its picture", || {
        live.status().borrow().source.not_the_best.is_none() && state(&live) == State::Live
    });
    assert_eq!(theatre.started().last(), Some(&Way::Own));
}

#[test]
fn an_xcode_that_does_not_fit_is_not_tried_twice() {
    let theatre = Theatre::with(&[Play::Misfits, Play::Misfits]);
    let live = theatre.open();
    live.pace(Pace::Full);
    wait_for("the last way", || state(&live) == State::Live);
    assert_eq!(theatre.started(), [Way::Own, Way::Stream, Way::Shots]);
    let why = live.status().borrow().source.not_the_best.clone();
    assert!(why.unwrap_or_default().contains("no SimScreen"));
}

#[test]
fn a_helper_that_says_nothing_is_given_up() {
    let theatre = Theatre::with(&[Play::Hangs]);
    let live = theatre.open();
    live.pace(Pace::Full);
    wait_for("a second try", || state(&live) == State::Live);
    assert_eq!(theatre.started(), [Way::Own, Way::Own]);
    assert!(theatre.has(&Note::Stopped));
}

#[test]
fn a_simulator_that_was_shut_down_comes_back_the_best_way() {
    let theatre = Theatre::with(&[]);
    let live = theatre.open();
    live.pace(Pace::Full);
    wait_for("the picture", || state(&live) == State::Live);

    theatre.script().power = Power::Off;
    theatre.breaks();
    let lost = State::Lost {
        why: "The simulator was shut down.".to_owned(),
        retrying: true,
    };
    wait_for("the loss", || state(&live) == lost);
    thread::sleep(Duration::from_millis(80));
    assert_eq!(theatre.started().len(), 1, "it was started while off");

    theatre.script().power = Power::On;
    wait_for("the return", || state(&live) == State::Live);
    assert_eq!(theatre.started(), [Way::Own, Way::Own]);
}

#[test]
fn a_helper_that_waits_for_a_new_boot_hears_that_nobody_looks() {
    let theatre = Theatre::with(&[]);
    let live = theatre.open();
    live.pace(Pace::Full);
    wait_for("the picture", || state(&live) == State::Live);
    theatre.script().power = Power::Off;
    let stage = theatre.script().stage.clone();
    if let Some(stage) = &stage {
        stage.power(Power::Off);
    }
    wait_for("the loss", || matches!(state(&live), State::Lost { .. }));

    live.pace(Pace::Paused);
    wait_for("the rest", || theatre.has(&Note::Paced(Pace::Paused)));

    assert_eq!(theatre.started().len(), 1);
}

#[test]
fn a_deleted_simulator_closes_the_screen() {
    let theatre = Theatre::with(&[]);
    let live = theatre.open();
    live.pace(Pace::Full);
    wait_for("the picture", || state(&live) == State::Live);
    theatre.script().power = Power::Gone;
    theatre.breaks();
    wait_for("the end", || matches!(state(&live), State::Closed(_)));
}

#[test]
fn a_finger_that_was_down_when_the_helper_died_is_lifted_by_the_next_one() {
    let theatre = Theatre::with(&[]);
    let live = theatre.open();
    live.pace(Pace::Full);
    wait_for("the picture", || state(&live) == State::Live);
    live.hand().send(touch(Phase::Down));
    live.hand().send(touch(Phase::Move));
    wait_for("the move", || theatre.carried().len() == 2);

    theatre.breaks();
    wait_for("the lift", || {
        theatre.carried() == [Phase::Down, Phase::Move, Phase::Cancel]
    });
    live.hand().send(touch(Phase::Move));
    live.hand().send(touch(Phase::Up));
    live.hand().send(touch(Phase::Down));
    live.hand().send(touch(Phase::Up));
    wait_for("the next touch", || theatre.carried().len() == 5);
    assert_eq!(theatre.carried()[3..], [Phase::Down, Phase::Up]);
}

#[test]
fn a_dead_helper_rests_while_nobody_looks() {
    let theatre = Theatre::with(&[]);
    let live = theatre.open();
    live.pace(Pace::Full);
    wait_for("the picture", || state(&live) == State::Live);
    live.pace(Pace::Paused);
    wait_for("the rest", || theatre.has(&Note::Paced(Pace::Paused)));
    theatre.breaks();
    wait_for("the loss", || matches!(state(&live), State::Lost { .. }));
    thread::sleep(Duration::from_millis(200));
    assert_eq!(theatre.started().len(), 1);
    live.pace(Pace::Full);
    wait_for("the return", || state(&live) == State::Live);
}

#[test]
fn two_simulators_do_not_know_of_each_other() {
    let (first, second) = (Theatre::with(&[]), Theatre::with(&[Play::Misfits]));
    let (one, other) = (first.open(), second.open());
    one.pace(Pace::Full);
    other.pace(Pace::Full);
    wait_for("both", || {
        state(&one) == State::Live && state(&other) == State::Live
    });
    one.hand().send(touch(Phase::Down));
    wait_for("the touch", || first.carried() == [Phase::Down]);
    one.close();
    wait_for("the end of the first", || first.has(&Note::Stopped));
    assert_eq!(state(&other), State::Live);
    assert_eq!(second.carried(), []);
    assert_eq!(second.started(), [Way::Own, Way::Stream]);
}
