use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError, Weak};
use std::thread;
use std::time::{Duration, Instant};

use super::Screen;
use super::canvas::{Canvas, HEIGHT};
use super::world::{Look, Scene, World};
use crate::live::{Act, Bell, Button, Clock, Feed, Grip, Key, Live, Pace, Source};

const NAME: &str = "The demo phone";
const THREAD: &str = "usta-demo-phone";
const BEAT: Duration = Duration::from_micros(16_667);
const LOOK_AGAIN: Duration = Duration::from_millis(1);
const ASLEEP: Duration = Duration::from_secs(3600);

#[derive(Default)]
struct ByHand {
    phones: Vec<Weak<Phone>>,
    left: Duration,
}

#[derive(Clone, Default)]
pub struct Beats {
    clock: Clock,
    by_hand: Option<Arc<Mutex<ByHand>>>,
    an_act: Duration,
    a_look: Duration,
    busy: Arc<Mutex<Vec<Instant>>>,
    is_over: Arc<AtomicBool>,
}

impl Beats {
    pub fn by_hand() -> Self {
        Self {
            clock: Clock::by_hand(),
            by_hand: Some(Arc::default()),
            ..Self::default()
        }
    }

    pub fn with_acts_of(self, an_act: Duration) -> Self {
        Self { an_act, ..self }
    }

    pub fn with_looks_of(self, a_look: Duration) -> Self {
        Self { a_look, ..self }
    }

    pub fn clock(&self) -> Clock {
        self.clock.clone()
    }

    pub fn end(&self) {
        self.is_over.store(true, Ordering::SeqCst);
    }

    pub fn is_waited_for(&self) -> bool {
        self.waiting() > 0
    }

    pub fn waiting(&self) -> usize {
        let now = self.clock.now();
        let busy = locked(&self.busy);
        busy.iter().filter(|until| **until > now).count()
    }

    pub(super) fn act(&self) {
        self.take(self.an_act);
    }

    pub(super) fn look(&self) {
        self.take(self.a_look);
    }

    fn take(&self, time: Duration) {
        if time.is_zero() {
            return;
        }
        if self.are_real() {
            thread::sleep(time);
            return;
        }
        let until = self.clock.now() + time;
        locked(&self.busy).push(until);
        while self.clock.now() < until && !self.is_over.load(Ordering::SeqCst) {
            thread::sleep(LOOK_AGAIN);
        }
        let mut busy = locked(&self.busy);
        if let Some(at) = busy.iter().position(|known| *known == until) {
            busy.swap_remove(at);
        }
    }

    pub fn advance(&self, by: Duration) {
        let Some(hand) = &self.by_hand else {
            return;
        };
        self.clock.advance(by);
        let mut hand = locked(hand);
        hand.left += by;
        hand.phones.retain(|phone| phone.strong_count() > 0);
        while hand.left >= BEAT {
            hand.left -= BEAT;
            for phone in hand.phones.iter().filter_map(Weak::upgrade) {
                phone.beat();
            }
        }
    }

    fn follow(&self, phone: &Arc<Phone>) {
        if let Some(hand) = &self.by_hand {
            locked(hand).phones.push(Arc::downgrade(phone));
        }
    }

    fn are_real(&self) -> bool {
        self.by_hand.is_none()
    }
}

struct Inside {
    world: World,
    canvas: Canvas,
    shown: Option<Scene>,
}

pub(super) struct Phone {
    inside: Mutex<Inside>,
    feed: Mutex<Option<Feed>>,
    bell: Arc<Bell>,
}

fn locked<T>(shared: &Mutex<T>) -> MutexGuard<'_, T> {
    shared.lock().unwrap_or_else(PoisonError::into_inner)
}

pub(super) fn switched_on(beats: &Beats, model: &str) -> (Arc<Phone>, Live) {
    let phone = Arc::new(Phone {
        inside: Mutex::new(Inside {
            world: World::default(),
            canvas: Canvas::default(),
            shown: None,
        }),
        feed: Mutex::default(),
        bell: Arc::default(),
    });
    let grip = Grip {
        fingers: 2,
        types: true,
        turns: true,
        buttons: vec![Button::Home, Button::Lock],
        ..Grip::default()
    };
    let touched = Arc::clone(&phone);
    let source = Source::best(NAME, grip);
    let (live, feed) = Live::open_by(beats.clock.clone(), model, source, move |act, _| {
        touched.take(act);
        Ok(())
    });
    *locked(&phone.feed) = Some(feed.clone());
    beats.follow(&phone);
    let (running, real) = (Arc::clone(&phone), beats.are_real());
    let started = thread::Builder::new()
        .name(THREAD.to_owned())
        .spawn(move || running.run(&feed, real));
    if let Err(error) = started {
        tracing::error!(%error, "the demo phone has no thread");
    }
    (phone, live)
}

impl Phone {
    pub(super) fn scene(&self) -> Scene {
        locked(&self.inside).world.scene
    }

    pub(super) fn go(&self, screen: Screen) {
        self.change(|world| world.go(screen));
    }

    pub(super) fn look_like(&self, change: impl FnOnce(&mut Look)) {
        self.change(|world| change(&mut world.scene.look));
    }

    pub(super) fn turn(&self) {
        self.change(World::turn);
    }

    pub(super) fn scroll_by(&self, share: f32) {
        self.change(|world| world.scroll_by(share * HEIGHT as f32));
    }

    fn change(&self, change: impl FnOnce(&mut World)) {
        change(&mut locked(&self.inside).world);
        self.bell.ring();
    }

    fn take(&self, act: Act) {
        self.change(|world| match act {
            Act::Touch(touch) => world.touch(touch),
            Act::Turn(_) => world.turn(),
            Act::Button(Button::Home) => world.go(Screen::SignIn),
            Act::Button(Button::Lock) => world.scene.locked = !world.scene.locked,
            Act::Press(press) => match press.key {
                Key::Enter => world.go(world.scene.screen.next()),
                Key::Escape => world.go(world.scene.screen.previous()),
                _ => {}
            },
            Act::Button(_) | Act::Hover(_) | Act::Wheel(_) | Act::Text(_) => {}
        });
    }

    fn beat(&self) -> bool {
        let moving = locked(&self.inside).world.beat();
        self.draw();
        moving
    }

    fn draw(&self) {
        let mut inside = locked(&self.inside);
        let scene = inside.world.scene;
        if inside.shown != Some(scene) {
            match inside.canvas.picture(scene) {
                Ok(picture) => {
                    inside.shown = Some(scene);
                    if let Some(feed) = locked(&self.feed).as_ref() {
                        feed.show(picture);
                    }
                }
                Err(error) => tracing::warn!(%error, "the demo phone drew nothing"),
            }
        }
    }

    fn run(&self, feed: &Feed, real: bool) {
        let mut wish = feed.wish();
        let mut beaten = Instant::now() - BEAT;
        let mut moving = false;
        while !wish.closed {
            if wish.pace == Pace::Paused {
                wish = feed.rest_beside(&self.bell, wish, ASLEEP);
                continue;
            }
            let since = beaten.elapsed();
            if moving && since < BEAT {
                wish = feed.rest(wish, BEAT - since);
                continue;
            }
            beaten = Instant::now();
            if real {
                moving = self.beat();
            } else {
                self.draw();
            }
            if !moving {
                wish = feed.rest_beside(&self.bell, wish, ASLEEP);
            }
        }
        locked(&self.feed).take();
    }
}
