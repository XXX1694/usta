use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

use serde_json::{Value, json};

use super::chrome::VIEWPORT;
use super::encoded::bytes_in;
use super::inbox::{Cast, Inbox};
use super::keys;
use super::wire::{Heard, Pen, Wire, answer_dialog};
use crate::error::DeviceError;
use crate::frame::Frame;
use crate::live::{
    Act, Button, Feed, Grip, Live, Pace, Phase, Picture, Place, Source, State, Touch, Wheel,
};

const NAME: &str = "Chrome";
const THREAD: &str = "usta-page";
const CRASHED: &str = "The page crashed.";
const CLOSED: &str = "The browser has closed.";
const QUALITY: u32 = 85;
const EVERY_FRAME: u32 = 1;
const FEW_FRAMES: u32 = 12;
const GLANCE: Duration = Duration::from_millis(250);
const ASLEEP: Duration = Duration::from_secs(3600);
const DOUBLE_CLICK: Duration = Duration::from_millis(400);
const SAME_SPOT: f64 = 6.0;
const OUTSIDE: Place = Place { x: -1.0, y: -1.0 };
const PASTED_FROM: usize = 24;

#[derive(Clone)]
struct Page {
    pen: Arc<Pen>,
    session: Arc<str>,
}

impl Page {
    fn tell(&self, method: &str, params: Value) -> Result<(), DeviceError> {
        self.pen.tell(Some(&self.session), method, params)
    }

    fn mouse(&self, event: Value) -> Result<(), DeviceError> {
        self.tell("Input.dispatchMouseEvent", event)
    }
}

pub(super) fn over(wire: &Wire, session: &str) -> Live {
    let page = Page {
        pen: wire.pen(),
        session: session.into(),
    };
    let grip = Grip {
        fingers: 1,
        hovers: true,
        wheels: true,
        types: true,
        turns: false,
        buttons: vec![Button::Back],
    };
    let mut mouse = Mouse::over(page.clone());
    let (live, feed) = Live::open("", Source::best(NAME, grip), move |act, _| mouse.carry(act));
    let (shown, answering) = (feed.clone(), page.clone());
    wire.overheard_by(move |heard| match heard {
        Heard::Cast(cast) => show(cast, &answering, &shown),
        Heard::Crashed => shown.say(State::Lost {
            why: CRASHED.to_owned(),
            retrying: false,
        }),
        Heard::Closed => shown.say(State::Closed(CLOSED.to_owned())),
    });
    let inbox = wire.shared_inbox();
    let watching = thread::Builder::new()
        .name(THREAD.to_owned())
        .spawn(move || follow(&page, &inbox, &feed));
    if let Err(error) = watching {
        tracing::error!(%error, "the live page has no thread");
    }
    live
}

fn show(cast: Cast, page: &Page, feed: &Feed) {
    let shown = bytes_in(&cast.data)
        .and_then(|bytes| Picture::encoded(Arc::new(Frame::jpeg(bytes))))
        .map(|picture| feed.show(picture));
    if let Err(error) = shown {
        tracing::debug!(%error, "a frame of the page could not be read");
    }
    let _ = page.tell("Page.screencastFrameAck", json!({ "sessionId": cast.ack }));
}

fn follow(page: &Page, inbox: &Mutex<Inbox>, feed: &Feed) {
    let mut known = feed.wish();
    let mut casting = Pace::Paused;
    while !known.closed && !feed.is_over() {
        if known.pace != casting {
            if recast(page, casting, known.pace).is_err() {
                return;
            }
            casting = known.pace;
        }
        let patience = if casting == Pace::Paused {
            ASLEEP
        } else {
            GLANCE
        };
        let restarts = known.restarts;
        known = feed.rest(known, patience);
        if known.restarts != restarts {
            let _ = page.tell("Page.reload", json!({}));
        }
        if casting != Pace::Paused {
            let _ = answer_dialog(inbox, &page.pen, Some(&page.session));
        }
    }
    if casting != Pace::Paused {
        let _ = page.tell("Page.stopScreencast", json!({}));
    }
}

fn recast(page: &Page, before: Pace, now: Pace) -> Result<(), DeviceError> {
    if before != Pace::Paused {
        page.tell("Page.stopScreencast", json!({}))?;
    }
    let nth = match now {
        Pace::Full => EVERY_FRAME,
        Pace::Low => FEW_FRAMES,
        Pace::Paused => return Ok(()),
    };
    let wanted = json!({
        "format": "jpeg",
        "quality": QUALITY,
        "maxWidth": VIEWPORT.0,
        "maxHeight": VIEWPORT.1,
        "everyNthFrame": nth,
    });
    page.tell("Page.startScreencast", wanted)
}

struct Click {
    at: (f64, f64),
    when: std::time::Instant,
    count: u32,
}

struct Mouse {
    page: Page,
    last: Option<Click>,
}

impl Mouse {
    fn over(page: Page) -> Self {
        Self { page, last: None }
    }

    fn carry(&mut self, act: Act) -> Result<(), DeviceError> {
        match act {
            Act::Touch(touch) => self.touch(touch),
            Act::Hover(at) => self.moved(at, false),
            Act::Wheel(wheel) => self.wheel(wheel),
            Act::Text(text) => self.text(&text),
            Act::Press(press) => {
                let stroke = keys::pressed(press);
                self.key(stroke.down())?;
                self.key(stroke.up())
            }
            Act::Button(Button::Back) => self.page.tell(
                "Runtime.evaluate",
                json!({ "expression": "history.back()" }),
            ),
            Act::Button(_) | Act::Turn(_) => Ok(()),
        }
    }

    fn touch(&mut self, touch: Touch) -> Result<(), DeviceError> {
        match touch.phase {
            Phase::Down => {
                self.moved(touch.first, false)?;
                let count = self.clicks(on_page(touch.first));
                self.button("mousePressed", touch.first, 1, count)
            }
            Phase::Move => self.moved(touch.first, true),
            Phase::Up => {
                let count = self.last.as_ref().map_or(1, |click| click.count);
                self.button("mouseReleased", touch.first, 0, count)
            }
            Phase::Cancel => {
                self.last = None;
                self.moved(OUTSIDE, true)?;
                self.button("mouseReleased", OUTSIDE, 0, 0)
            }
        }
    }

    fn clicks(&mut self, at: (f64, f64)) -> u32 {
        let now = std::time::Instant::now();
        let count = self
            .last
            .as_ref()
            .filter(|last| now.duration_since(last.when) < DOUBLE_CLICK)
            .filter(|last| (last.at.0 - at.0).hypot(last.at.1 - at.1) < SAME_SPOT)
            .map_or(1, |last| last.count + 1);
        self.last = Some(Click {
            at,
            when: now,
            count,
        });
        count
    }

    fn button(&self, kind: &str, at: Place, held: u32, count: u32) -> Result<(), DeviceError> {
        let (x, y) = on_page(at);
        self.page.mouse(json!({
            "type": kind, "x": x, "y": y, "button": "left", "buttons": held, "clickCount": count,
        }))
    }

    fn moved(&self, at: Place, held: bool) -> Result<(), DeviceError> {
        let (x, y) = on_page(at);
        let (button, buttons) = if held { ("left", 1) } else { ("none", 0) };
        self.page.mouse(json!({
            "type": "mouseMoved", "x": x, "y": y, "button": button, "buttons": buttons,
        }))
    }

    fn wheel(&self, wheel: Wheel) -> Result<(), DeviceError> {
        if wheel.by == (0.0, 0.0) {
            return Ok(());
        }
        let (x, y) = on_page(wheel.at);
        let (across, down) = on_page(Place::new(wheel.by.0, wheel.by.1));
        self.page.mouse(json!({
            "type": "mouseWheel", "x": x, "y": y, "deltaX": -across, "deltaY": -down,
        }))
    }

    fn text(&self, text: &str) -> Result<(), DeviceError> {
        let typed = text.chars().count() < PASTED_FROM && !text.contains('\n');
        if !typed {
            return self.page.tell("Input.insertText", json!({ "text": text }));
        }
        for letter in text.chars() {
            let stroke = keys::typed(letter);
            self.key(stroke.down())?;
            self.key(stroke.up())?;
        }
        Ok(())
    }

    fn key(&self, event: Value) -> Result<(), DeviceError> {
        self.page.tell("Input.dispatchKeyEvent", event)
    }
}

fn on_page(at: Place) -> (f64, f64) {
    (
        f64::from(at.x) * f64::from(VIEWPORT.0),
        f64::from(at.y) * f64::from(VIEWPORT.1),
    )
}
