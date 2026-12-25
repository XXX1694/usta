use std::collections::{BTreeMap, HashMap};
use std::sync::{Arc, Barrier, Mutex};
use std::time::{Duration, Instant};

use ade_board::{
    Act, Aim, Board, BoardState, Doing, Expect, LaneIs, Limit, Order, Patience, Place, Platform,
    RunIs, RunState, Scenario, Seat, Seats, Step, Variant,
};
use ade_devices::live::{Area, Feed, Grip, Live, Memory, Picture, Source};
use ade_devices::{Before, Bounds, Frame, Node, Setting, Target};

pub const PASSWORD: &str = "hunter2-никому";

#[derive(Clone, Default)]
pub struct Traits {
    pub sign_in: Option<&'static str>,
    pub total: Option<&'static str>,
    pub lacks: Option<&'static str>,
    pub slow: Duration,
    pub refuses: Option<&'static str>,
    pub keeps: Option<&'static str>,
    pub breaks: bool,
    pub crashes: bool,
    pub will_not_start: bool,
    pub meets: Option<Arc<Barrier>>,
    pub paints: Option<[u8; 3]>,
    pub ticks: bool,
    pub wide: u32,
    pub mood: &'static str,
    pub hides_the_button: bool,
}

pub type Log = Arc<Mutex<Vec<String>>>;

pub struct Phones {
    pub traits: HashMap<&'static str, Traits>,
    pub log: Log,
}

pub struct Phone {
    id: String,
    traits: Traits,
    log: Log,
    signed_in: bool,
    email: String,
    crashed: bool,
    shade: u8,
    taken: usize,
    live: Live,
    feed: Feed,
}

fn part(role: &str, name: &str, reference: &str, row: i32) -> Node {
    Node {
        name: name.to_owned(),
        reference: reference.to_owned(),
        bounds: Some(Bounds {
            x: 20,
            y: 100 * row,
            width: 360,
            height: 60,
        }),
        ..Node::new(role)
    }
}

fn in_fours(text: &str) -> String {
    let letters: Vec<char> = text.chars().collect();
    let fours: Vec<String> = letters
        .chunks(4)
        .map(|four| four.iter().collect())
        .collect();
    fours.join(" ")
}

impl Phone {
    fn note(&self, line: impl std::fmt::Display) {
        self.log.lock().unwrap().push(format!("{} {line}", self.id));
    }

    fn page(&self) -> Node {
        let children = if self.signed_in {
            vec![
                part("heading", "Cart", "e2", 1),
                part("text", "1 item", "e3", 2),
                Node {
                    value: self.traits.total.unwrap_or("12 ₸").to_owned(),
                    ..part("text", "Total", "e4", 3)
                },
                Node {
                    states: vec!["disabled".to_owned()],
                    ..part("button", "Pay", "e5", 4)
                },
                part("link", "Help", "e6", 5),
            ]
        } else {
            vec![
                Node {
                    value: self.email.clone(),
                    ..part("textbox", "Email", "e2", 1)
                },
                Node {
                    secret: true,
                    ..part("textbox", "Password", "e3", 2)
                },
                part("button", self.traits.sign_in.unwrap_or("Sign in"), "e4", 3),
            ]
        };
        let lacks = self.traits.lacks;
        Node {
            bounds: Some(Bounds {
                x: 0,
                y: 0,
                width: 400,
                height: 800,
            }),
            children: children
                .into_iter()
                .filter(|child| Some(child.name.as_str()) != lacks)
                .collect(),
            ..Node::new("screen")
        }
    }

    fn redraw(&mut self) {
        self.shade = self.shade.wrapping_add(40);
        let memory = Memory::holding(&vec![self.shade; 40 * 80 * 4]).unwrap();
        self.feed
            .show(Picture::rgba(Arc::new(memory), (40, 80), 160).unwrap());
    }
}

impl Seat for Phone {
    fn screen(&self) -> String {
        self.id.clone()
    }

    fn live(&self) -> Option<Live> {
        Some(self.live.clone())
    }

    fn look(&mut self) -> Result<Node, String> {
        std::thread::sleep(self.traits.slow);
        Ok(self.page())
    }

    fn act(&mut self, doing: &Doing<'_>) -> Result<(), String> {
        self.redraw();
        match doing {
            Doing::Open(app) => {
                if let Some(meets) = &self.traits.meets {
                    meets.wait();
                }
                self.signed_in = false;
                self.note(format!("open {app}"));
            }
            Doing::Tap { target, .. } => {
                assert!(!self.traits.breaks, "a bug in a driver");
                let page = self.page();
                let name = match target {
                    Target::Element(reference) => page.find(reference).unwrap().name.clone(),
                    Target::Point { x, y } => format!("{x},{y}"),
                };
                self.note(format!("tap {name}"));
                if self.traits.crashes {
                    self.crashed = true;
                    return Err("the pipe is closed".to_owned());
                }
                self.signed_in |= Some(name.as_str()) == self.traits.sign_in.or(Some("Sign in"));
            }
            Doing::Type {
                text, secret, into, ..
            } => {
                if into.is_some_and(|field| field.name == "Email") {
                    self.email = in_fours(text);
                }
                self.note(format!("type {text} secret {secret}"));
            }
            Doing::Press(key) => self.note(format!("press {}", key.name())),
            Doing::Swipe { from, to } => self.note(format!("swipe {from:?} {to:?}")),
        }
        Ok(())
    }

    fn checked(&mut self, words: &str, passed: bool) {
        self.note(format!("checked {words} {passed}"));
    }

    fn still(&mut self) -> Result<Frame, String> {
        self.taken += 1;
        let (clock, wide) = (
            self.traits.ticks && self.taken.is_multiple_of(2),
            self.traits.wide,
        );
        let button = self.traits.paints.unwrap_or([9, 90, 200]);
        let picture = image::RgbImage::from_fn(200 + wide, 400, |x, y| {
            image::Rgb(match (x, y) {
                (10..60, 4..16) if clock => [20, 20, 20],
                (20..180, 200..240) => button,
                _ => [250, 250, 250],
            })
        });
        let mut bytes = std::io::Cursor::new(Vec::new());
        picture
            .write_to(&mut bytes, image::ImageFormat::Png)
            .unwrap();
        Ok(Frame::png(bytes.into_inner()))
    }

    fn private(&mut self) -> Result<Vec<Area>, String> {
        let button = Area {
            left: 0.1,
            top: 0.5,
            width: 0.8,
            height: 0.1,
        };
        let hides = self.traits.hides_the_button;
        Ok(hides.then_some(button).into_iter().collect())
    }

    fn mood(&mut self) -> String {
        self.traits.mood.to_owned()
    }

    fn set(&mut self, setting: &Setting, _: &str) -> Result<Before, String> {
        if self.traits.refuses == Some(setting.name()) {
            return Err("it is not known here".to_owned());
        }
        self.note(format!("set {setting:?}"));
        Ok(Before::new(setting.name(), "", "as it was"))
    }

    fn put_back(&mut self, before: &Before) -> Result<(), String> {
        if self.traits.keeps == Some(before.setting) {
            return Err("the device does not answer".to_owned());
        }
        self.note(format!("put back {}", before.setting));
        Ok(())
    }

    fn quit_app(&mut self, app: &str) -> Result<(), String> {
        self.note(format!("quit {app}"));
        Ok(())
    }

    fn crashed(&mut self) -> bool {
        self.crashed
    }

    fn leave(self: Box<Self>) -> Result<(), String> {
        self.note("leave");
        Ok(())
    }
}

impl Seats for Phones {
    fn place(&self, _: &str, device: &str) -> Result<Place, String> {
        let (kind, _) = self
            .traits
            .get_key_value(device)
            .ok_or(format!("There is no device {device}."))?;
        let platform = Platform::of_device(kind).unwrap();
        let name = kind.split_once(':').map_or("Web page", |(_, name)| name);
        Ok(Place {
            device: device.to_owned(),
            name: name.to_owned(),
            platform,
        })
    }

    fn take(&self, _: &str, place: &Place, _: &dyn Fn() -> bool) -> Result<Box<dyn Seat>, String> {
        let kind = place.device.split('#').next().unwrap();
        let traits = self.traits[kind].clone();
        if traits.will_not_start {
            return Err("it did not boot".to_owned());
        }
        let (live, feed) = Live::open("", Source::best("fake", Grip::default()), |_, _| Ok(()));
        Ok(Box::new(Phone {
            id: place.device.clone(),
            traits,
            log: Arc::clone(&self.log),
            signed_in: false,
            email: String::new(),
            crashed: false,
            shade: 0,
            taken: 0,
            live,
            feed,
        }))
    }
}

pub const TWO: &str = "ios:Two";
pub const NINE: &str = "android:Nine";
pub const WEB: &str = "web";

pub struct Desk {
    pub board: Board,
    pub log: Log,
    _reports: tempfile::TempDir,
}

pub fn quick() -> Patience {
    Patience {
        find: Duration::from_millis(150),
        check: Duration::from_millis(100),
        quiet: Duration::from_millis(300),
        pause: Duration::from_millis(5),
        still: None,
    }
}

pub const ROOMY: Limit = Limit {
    gigabytes: 64.0,
    cores: 32.0,
};

pub fn desk(traits: &[(&'static str, Traits)]) -> Desk {
    desk_with(traits, ROOMY)
}

pub fn desk_with(traits: &[(&'static str, Traits)], limit: Limit) -> Desk {
    let log = Log::default();
    let phones = Phones {
        traits: traits.iter().cloned().collect(),
        log: Arc::clone(&log),
    };
    let reports = tempfile::tempdir().unwrap();
    Desk {
        board: Board::with(Arc::new(phones), reports.path(), limit, quick())
            .told_of_short_memory_by(|| false),
        log,
        _reports: reports,
    }
}

pub fn aim(role: &str, name: &str) -> Aim {
    Aim::named(role, name)
}

pub fn check(name: &str, of: Aim, expect: Expect) -> Step {
    Step::from(Act::Check {
        name: name.to_owned(),
        of,
        expect,
    })
}

pub fn sign_in() -> Scenario {
    Scenario {
        name: "Sign in".to_owned(),
        apps: Platform::ALL
            .map(|platform| (platform, format!("com.shop.{}", platform.word())))
            .into(),
        secrets: BTreeMap::from([("password".to_owned(), "of the test user".to_owned())]),
        steps: vec![
            Step::from(Act::Type {
                text: "{password}".to_owned(),
                into: Some(aim("textbox", "Password")),
            }),
            Step::from(Act::Tap(aim("button", "Sign in"))),
            check("The cart is open", aim("heading", "Cart"), Expect::There),
            check(
                "The total is right",
                aim("text", "Total"),
                Expect::Value("12 ₸".to_owned()),
            ),
        ],
        ..Scenario::default()
    }
}

impl Desk {
    pub fn order(&self, devices: &[&str], variants: Vec<Variant>) -> Order {
        Order {
            scenario: sign_in(),
            owner: "a session".to_owned(),
            devices: devices.iter().map(|device| (*device).to_owned()).collect(),
            variants,
            values: BTreeMap::from([("password".to_owned(), PASSWORD.to_owned())]),
        }
    }

    pub fn state(&self) -> Arc<BoardState> {
        self.board.state().borrow().clone()
    }

    pub fn run(&self, id: &str) -> Arc<RunState> {
        Arc::clone(self.state().run(id).unwrap())
    }

    pub fn until(&self, id: &str, what: &str, done: impl Fn(&RunState) -> bool) -> Arc<RunState> {
        let gives_up = Instant::now() + Duration::from_secs(20);
        loop {
            let run = self.run(id);
            if done(&run) {
                return run;
            }
            assert!(Instant::now() < gives_up, "no {what}: {run:#?}");
            std::thread::sleep(Duration::from_millis(2));
        }
    }

    pub fn finished(&self, id: &str) -> Arc<RunState> {
        self.until(id, "end", |run| run.is != RunIs::Going)
    }

    pub fn lines(&self, device: &str) -> Vec<String> {
        let log = self.log.lock().unwrap();
        log.iter()
            .filter_map(|line| line.strip_prefix(&format!("{device} ")))
            .map(str::to_owned)
            .collect()
    }
}

pub fn why(state: &LaneIs) -> &str {
    match state {
        LaneIs::Failed { why, .. } => why,
        other => panic!("not failed: {other:?}"),
    }
}
