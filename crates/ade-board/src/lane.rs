use std::collections::BTreeMap;
use std::thread;
use std::time::{Duration, Instant};

use ade_devices::live::Clock;
use ade_devices::{Before, Frame, Node};

use crate::aim::{Aim, Found, Purpose, names_on, short};
use crate::compare::{Seen, compare, fingerprint, seen_in};
use crate::hidden::{hide, hide_in};
use crate::scenario::{Act, Expect, Platform, Scenario, Step, Way, filled};
use crate::seat::{Doing, Seat, Stop};
use crate::variant::Variant;

type Spot = (i32, i32);

const MIDDLE: f32 = 0.5;
const EDGE: f32 = 0.08;
const MOST_NAMES: usize = 200;
const STOPPED: &str = "stopped";
const CRASHED: &str = "the app or the page crashed";

#[derive(Clone, Copy, Debug)]
pub struct Patience {
    pub find: Duration,
    pub check: Duration,
    pub quiet: Duration,
    pub pause: Duration,
}

impl Patience {
    pub fn of_a_list() -> Self {
        Self {
            find: Duration::from_secs(6),
            check: Duration::from_secs(4),
            quiet: Duration::from_secs(4),
            pause: Duration::from_millis(60),
        }
    }
}

impl Default for Patience {
    fn default() -> Self {
        Self {
            find: Duration::from_secs(12),
            check: Duration::from_secs(6),
            quiet: Duration::from_secs(8),
            pause: Duration::from_millis(250),
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Outcome {
    Passed,
    NotChecked,
    Failed(String),
    Stopped,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Done {
    pub outcome: Outcome,
    pub took: Duration,
    pub seen: Option<Seen>,
    pub on_screen: Vec<String>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Played {
    pub all: bool,
    pub at: usize,
    pub last: Done,
}

pub struct Script<'a> {
    pub scenario: &'a Scenario,
    pub platform: Platform,
    pub variant: &'a Variant,
    pub values: &'a BTreeMap<String, String>,
    pub patience: Patience,
    pub clock: &'a Clock,
}

pub struct Player<'a> {
    script: Script<'a>,
    seat: &'a mut dyn Seat,
    stop: &'a Stop,
    page: Option<Node>,
    next: Option<(Aim, Purpose)>,
    changed: Vec<Before>,
}

impl<'a> Player<'a> {
    pub fn new(script: Script<'a>, seat: &'a mut dyn Seat, stop: &'a Stop) -> Self {
        Self {
            script,
            seat,
            stop,
            page: None,
            next: None,
            changed: Vec::new(),
        }
    }

    fn app(&self) -> Result<&'a str, String> {
        let platform = self.script.platform;
        let app = self.script.scenario.apps.get(&platform);
        app.map(String::as_str).ok_or_else(|| {
            format!(
                "the scenario names no app for {0}: add {0} under [apps]",
                platform.word()
            )
        })
    }

    pub fn prepare(&mut self) -> Result<(), String> {
        let app = self.app()?;
        self.seat.quit_app(app)?;
        for setting in self.script.variant.before_the_app() {
            self.stopped()?;
            let before = self
                .seat
                .set(&setting, app)
                .map_err(|why| format!("the {} could not be set: {why}", setting.name()))?;
            self.changed.push(before);
        }
        self.stopped()?;
        self.seat.act(&Doing::Open(app))?;
        self.settle()?;
        if let Some(setting) = self.script.variant.after_the_app() {
            let before = self
                .seat
                .set(&setting, app)
                .map_err(|why| format!("the {} could not be set: {why}", setting.name()))?;
            self.changed.push(before);
            self.settle()?;
        }
        Ok(())
    }

    pub fn plays(&mut self, steps: &[Step], mut tell: impl FnMut(&Step, &Done)) -> Played {
        for (at, step) in steps.iter().enumerate() {
            self.comes_next(steps.get(at + 1));
            let done = self.play(step);
            tell(step, &done);
            if matches!(done.outcome, Outcome::Failed(_) | Outcome::Stopped) {
                return Played {
                    all: false,
                    at,
                    last: done,
                };
            }
            if at + 1 == steps.len() {
                return Played {
                    all: true,
                    at,
                    last: done,
                };
            }
        }
        Played {
            all: true,
            at: 0,
            last: Done {
                outcome: Outcome::Passed,
                took: Duration::ZERO,
                seen: None,
                on_screen: Vec::new(),
            },
        }
    }

    pub fn comes_next(&mut self, step: Option<&Step>) {
        let platform = self.script.platform;
        let target = |step: &Step, aim: &Aim| step.aim_on(platform, aim).clone();
        self.next = step.and_then(|step| match &step.act {
            Act::Tap(aim) => Some((target(step, aim), Purpose::Press)),
            Act::Type {
                into: Some(aim), ..
            } => Some((target(step, aim), Purpose::Type)),
            _ => None,
        });
    }

    fn says_where_it_goes(&mut self, before: &Node) {
        let next = self.next.as_ref();
        let found = next.and_then(|(aim, purpose)| aim.find_to(*purpose, before));
        if let Some(Found::Element(node)) = found {
            self.seat.heads_for(&node);
        }
    }

    pub fn page(&self) -> Option<&Node> {
        self.page.as_ref()
    }

    pub fn still(&mut self) -> Result<Frame, String> {
        self.seat.still()
    }

    pub fn put_back(&mut self) -> Vec<String> {
        let mut left = Vec::new();
        while let Some(before) = self.changed.pop() {
            if let Err(why) = self.seat.put_back(&before) {
                let was = if before.was().is_empty() {
                    "it was not set before".to_owned()
                } else {
                    format!("it was {}", before.was())
                };
                left.push(format!(
                    "The {} could not be put back ({why}), {was}.",
                    before.setting
                ));
            }
        }
        left
    }

    pub fn play(&mut self, step: &Step) -> Done {
        let begun = self.script.clock.now();
        let mut seen = None;
        let outcome = match self.doing(step, &mut seen) {
            Ok(outcome) => outcome,
            Err(_) if self.stop.is_wanted() => Outcome::Stopped,
            Err(_) if self.seat.crashed() => Outcome::Failed(CRASHED.to_owned()),
            Err(why) => Outcome::Failed(hide(&why, self.script.values)),
        };
        if let Act::Check { name, .. } = &step.act
            && outcome != Outcome::Stopped
        {
            self.seat.checked(&short(name), outcome == Outcome::Passed);
        }
        let mut on_screen = self.page.as_ref().map(names_on).unwrap_or_default();
        on_screen.truncate(MOST_NAMES);
        Done {
            outcome,
            took: self.script.clock.now().duration_since(begun),
            seen,
            on_screen,
        }
    }

    fn doing(&mut self, step: &Step, seen: &mut Option<Seen>) -> Result<Outcome, String> {
        self.stopped()?;
        let platform = self.script.platform;
        match &step.act {
            Act::Open(target) => self.act(&Doing::Open(target))?,
            Act::Tap(aim) => {
                let found = self.found(step.aim_on(platform, aim), Purpose::Press)?;
                *seen = found.node().map(seen_in);
                self.act(&Doing::Tap {
                    target: found.target(),
                    node: found.node(),
                })?;
            }
            Act::Type { text, into } => {
                let field = match into {
                    Some(aim) => Some(self.found(step.aim_on(platform, aim), Purpose::Type)?),
                    None => None,
                };
                let node = field.as_ref().and_then(Found::node);
                *seen = node.map(seen_in);
                let typed = filled(text, self.script.values)
                    .map_err(|name| format!("there is no value for {{{name}}}"))?;
                let secret = typed != *text && filled(text, &BTreeMap::new()).is_err();
                self.act(&Doing::Type {
                    text: &typed,
                    shown: text,
                    into: node,
                    secret,
                })?;
            }
            Act::Press(key) => self.act(&Doing::Press(*key))?,
            Act::Swipe { way, by, on } => {
                let within = match on {
                    Some(aim) => Some(self.found(step.aim_on(platform, aim), Purpose::Look)?),
                    None => None,
                };
                let (from, to) = self.ends(*way, *by, within.as_ref())?;
                self.act(&Doing::Swipe { from, to })?;
            }
            Act::Wait(time) => {
                self.sleep(*time)?;
                self.page = None;
            }
            Act::WaitFor(aim) => {
                let found = self.found(step.aim_on(platform, aim), Purpose::Look)?;
                *seen = found.node().map(seen_in);
            }
            Act::Check { of, expect, .. } => {
                return self.check(step.aim_on(platform, of), expect, seen);
            }
            Act::Note(_) => return Ok(Outcome::NotChecked),
        }
        Ok(Outcome::Passed)
    }

    fn act(&mut self, doing: &Doing<'_>) -> Result<(), String> {
        self.stopped()?;
        let before = self.page.take();
        self.seat.act(doing)?;
        if let Some(before) = before.filter(|_| !matches!(doing, Doing::Open(_))) {
            self.says_where_it_goes(&before);
        }
        self.settle()
    }

    fn stopped(&self) -> Result<(), String> {
        if self.stop.is_wanted() {
            return Err(STOPPED.to_owned());
        }
        Ok(())
    }

    fn sleep(&self, time: Duration) -> Result<(), String> {
        let until = Instant::now() + time;
        loop {
            self.stopped()?;
            let left = until.saturating_duration_since(Instant::now());
            if left.is_zero() {
                return Ok(());
            }
            thread::sleep(left.min(self.script.patience.pause));
        }
    }

    fn look(&mut self) -> Result<&Node, String> {
        self.stopped()?;
        let mut page = self.seat.look()?;
        hide_in(&mut page, self.script.values);
        Ok(self.page.insert(page))
    }

    fn settle(&mut self) -> Result<(), String> {
        self.stopped()?;
        if let Some(Ok(mut page)) = self.seat.settled() {
            hide_in(&mut page, self.script.values);
            self.page = Some(page);
            return Ok(());
        }
        let gives_up = Instant::now() + self.script.patience.quiet;
        let mut last = None;
        loop {
            match self.look() {
                Ok(page) => {
                    let now = fingerprint(page);
                    if last.replace(now) == Some(now) {
                        return Ok(());
                    }
                }
                Err(why) if Instant::now() >= gives_up => return Err(why),
                Err(why) => {
                    self.stopped()?;
                    tracing::debug!(why, "the screen could not be read yet");
                    last = None;
                }
            }
            if Instant::now() >= gives_up {
                return Ok(());
            }
            self.sleep(self.script.patience.pause)?;
        }
    }

    fn until<T>(
        &mut self,
        patience: Duration,
        mut ready: impl FnMut(&Node) -> Result<T, String>,
    ) -> Result<T, String> {
        let gives_up = Instant::now() + patience;
        loop {
            let tried = match &self.page {
                Some(page) => ready(page),
                None => self.look().and_then(&mut ready),
            };
            match tried {
                Ok(value) => return Ok(value),
                Err(why) if Instant::now() >= gives_up => return Err(why),
                Err(_) => {
                    self.sleep(self.script.patience.pause)?;
                    self.page = None;
                }
            }
        }
    }

    fn found(&mut self, aim: &Aim, purpose: Purpose) -> Result<Found, String> {
        let find = |page: &Node| aim.find_to(purpose, page).ok_or_else(|| aim.missed(page));
        let at_once = match &self.page {
            Some(page) => find(page).ok(),
            None => None,
        };
        if let Some(found) = at_once {
            return Ok(found);
        }
        let came = self.until(self.script.patience.find, find)?;
        if purpose == Purpose::Look {
            return Ok(came);
        }
        self.settle()?;
        self.until(self.script.patience.find, find)
    }

    fn check(
        &mut self,
        aim: &Aim,
        expect: &Expect,
        seen: &mut Option<Seen>,
    ) -> Result<Outcome, String> {
        self.until(self.script.patience.check, |page| {
            let found = aim.find(page);
            let node = found.as_ref().and_then(Found::node);
            *seen = node.map(seen_in);
            compare(aim, expect, node, page)
        })
        .map(|()| Outcome::Passed)
    }

    fn ends(&mut self, way: Way, by: f32, within: Option<&Found>) -> Result<(Spot, Spot), String> {
        let page = match &self.page {
            Some(page) => page,
            None => self.look()?,
        };
        let whole = page.extent().or(self.usual_size());
        let (width, height) = whole.ok_or("the size of the screen is not known")?;
        let place = within.and_then(|found| match found {
            Found::Element(node) => node.bounds.map(|bounds| bounds.center()),
            Found::Place(place) => Some(*place),
        });
        let middle = place.unwrap_or((
            (width as f32 * MIDDLE) as i32,
            (height as f32 * MIDDLE) as i32,
        ));
        let along = |middle: i32, side: i32, forward: bool| {
            let half = side as f32 * by / 2.0;
            let sign = if forward { 1.0 } else { -1.0 };
            let kept = |at: f32| at.clamp(side as f32 * EDGE, side as f32 * (1.0 - EDGE)) as i32;
            let middle = middle as f32;
            (kept(middle - sign * half), kept(middle + sign * half))
        };
        let (x, y) = middle;
        Ok(match way {
            Way::Left | Way::Right => {
                let (from, to) = along(x, width, way == Way::Right);
                ((from, y), (to, y))
            }
            Way::Up | Way::Down => {
                let (from, to) = along(y, height, way == Way::Down);
                ((x, from), (x, to))
            }
        })
    }

    fn usual_size(&self) -> Option<(i32, i32)> {
        let (width, height) = ade_devices::web::VIEWPORT;
        let is_web = self.script.platform == Platform::Web;
        is_web.then_some((i32::try_from(width).ok()?, i32::try_from(height).ok()?))
    }
}

impl Drop for Player<'_> {
    fn drop(&mut self) {
        for left in self.put_back() {
            tracing::warn!(left, "a setting of a device was left changed");
        }
    }
}
