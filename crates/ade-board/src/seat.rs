use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use ade_devices::live::{Area, Live};
use ade_devices::{Before, Frame, Key, Node, Setting, Target};

use crate::variant::Place;

#[derive(Clone, Debug, PartialEq)]
pub enum Doing<'a> {
    Open(&'a str),
    Tap {
        target: Target,
        node: Option<&'a Node>,
    },
    Type {
        text: &'a str,
        shown: &'a str,
        into: Option<&'a Node>,
        secret: bool,
    },
    Press(Key),
    Swipe {
        from: (i32, i32),
        to: (i32, i32),
    },
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Covers {
    pub private: Vec<Area>,
    pub not_the_app: Vec<Area>,
}

pub trait Seat: Send {
    fn screen(&self) -> String;

    fn live(&self) -> Option<Live>;

    fn look(&mut self) -> Result<Node, String>;

    fn act(&mut self, doing: &Doing<'_>) -> Result<(), String>;

    fn heads_for(&mut self, _next: &Node) {}

    fn settled(&mut self) -> Option<Result<Node, String>> {
        None
    }

    fn checked(&mut self, words: &str, passed: bool);

    fn still(&mut self) -> Result<Frame, String>;

    fn covers(&mut self) -> Result<Covers, String> {
        Ok(Covers::default())
    }

    fn mood(&mut self) -> String {
        String::new()
    }

    fn set(&mut self, setting: &Setting, app: &str) -> Result<Before, String>;

    fn put_back(&mut self, before: &Before) -> Result<(), String>;

    fn quit_app(&mut self, app: &str) -> Result<(), String>;

    fn crashed(&mut self) -> bool;

    fn leave(self: Box<Self>) -> Result<(), String>;
}

pub trait Seats: Send + Sync + 'static {
    fn place(&self, owner: &str, device: &str) -> Result<Place, String>;

    fn take(
        &self,
        owner: &str,
        place: &Place,
        is_stopped: &dyn Fn() -> bool,
    ) -> Result<Box<dyn Seat>, String>;
}

#[derive(Clone, Debug, Default)]
pub struct Stop {
    own: Arc<AtomicBool>,
    whole: Option<Arc<AtomicBool>>,
}

impl Stop {
    #[must_use]
    pub fn of_a_part(&self) -> Self {
        Self {
            own: Arc::default(),
            whole: Some(Arc::clone(&self.own)),
        }
    }

    pub fn now(&self) {
        self.own.store(true, Ordering::SeqCst);
    }

    pub fn is_wanted(&self) -> bool {
        let whole = self.whole.as_ref();
        self.own.load(Ordering::SeqCst) || whole.is_some_and(|whole| whole.load(Ordering::SeqCst))
    }
}
