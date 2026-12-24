use std::sync::Arc;
use std::time::{Duration, Instant};

use ade_core::{AgentStatus, BusEvent, EventBus, Surface};
use ade_devices::live::{Act, Awake, Phase, Picture, Place, Touch};
use ade_devices::{DemoPhone, Device, DeviceError, Target};
use ade_mcp::{Listed, Machine, Toolbox};
use ade_ui::cockpit::PanelTab;
use ade_ui::glass::Screen;
use gpui_kit::{Entity, TestAppContext, VisualTestContext, px, size};
use tokio::sync::watch;

use super::{FRAMES, Frames, steps, within_budget};
use crate::support::{cockpit, feed, open_on, open_session, project, session, wait_until};

const ROWS: usize = 300;
const SESSIONS: usize = 15;
const FAR: f32 = 0.4;

struct Phones;

impl Machine for Phones {
    fn list(&self) -> Vec<Listed> {
        Vec::new()
    }

    fn start(&self, _: &str) -> Result<Box<dyn Device>, DeviceError> {
        Ok(Box::new(DemoPhone::default()))
    }
}

pub struct Desk<'a> {
    pub screens: Vec<Entity<Screen>>,
    pub cx: &'a mut VisualTestContext,
    _home: tempfile::TempDir,
    _toolbox: Toolbox,
}

pub fn desk(cx: &mut TestAppContext, phones: usize) -> Desk<'_> {
    let mut desk = desk_on(cx, phones, Arc::new(Phones));
    for _ in 0..2 {
        desk.touch(Phase::Down, 0.5);
        desk.touch(Phase::Up, 0.5);
        desk.settle();
    }
    desk
}

pub fn desk_on(cx: &mut TestAppContext, phones: usize, machine: Arc<dyn Machine>) -> Desk<'_> {
    let bus = EventBus::new(1_024);
    let (shell, cx) = open_on(cx, &bus);
    cx.executor().allow_parking();
    cx.simulate_resize(size(px(1440.), px(900.)));
    let harbor = project("harbor_app");
    let busy = session(&harbor, "Basket total", AgentStatus::Idle);
    let mut events = vec![
        BusEvent::Project(Arc::new(harbor.clone())),
        BusEvent::Session(Arc::new(busy.clone())),
    ];
    events.extend((1..SESSIONS).map(|at| {
        let title = format!("Another task {at}");
        BusEvent::Session(Arc::new(session(&harbor, &title, AgentStatus::Idle)))
    }));
    events.extend(steps(&busy, 0, ROWS));
    feed(&shell, cx, events);
    open_session(&shell, cx, busy.id);
    let home = tempfile::tempdir().unwrap();
    let toolbox = Toolbox::on(bus, home.path(), machine);
    let cockpit = cockpit(&shell, cx);
    cockpit.update(cx, |cockpit, cx| {
        cockpit.use_tools(toolbox.clone(), None, cx);
        cockpit.show_panel(PanelTab::Preview, cx);
    });
    for phone in 0..phones {
        toolbox
            .hand_over(busy.id, &format!("ios:phone-{phone}"))
            .unwrap();
    }
    let platform = toolbox.viewport(busy.id).screens()[0].platform();
    if platform == "android" {
        cockpit.update(cx, |cockpit, cx| {
            cockpit.show_surface(Surface::Android, cx);
        });
    }
    let panel = shell.read_with(cx, |shell, _| shell.panel().clone());
    wait_until(cx, "every phone", |cx| {
        panel.read_with(cx, |panel, cx| panel.shown_screens(busy.id, cx)) == phones
    });
    let screens = panel.read_with(cx, |panel, _| panel.screens(busy.id));
    Desk {
        screens,
        cx,
        _home: home,
        _toolbox: toolbox,
    }
}

impl Desk<'_> {
    pub fn touch(&mut self, phase: Phase, y: f32) {
        for screen in &self.screens {
            let touch = Touch::one(phase, Place::new(0.5, y));
            screen.read_with(self.cx, |screen, _| {
                screen.live().hand().send(Act::Touch(touch));
            });
        }
    }

    pub fn settle(&mut self) {
        std::thread::sleep(Duration::from_millis(60));
        self.cx.run_until_parked();
    }

    fn wait_for_new_pictures(&self) {
        let deadline = Instant::now() + Duration::from_secs(5);
        let ready = |screen: &Entity<Screen>| {
            screen.read_with(self.cx, |screen, _| {
                screen.is_settled() && screen.has_news()
            })
        };
        while !self.screens.iter().all(ready) {
            assert!(Instant::now() < deadline, "no new picture");
            std::thread::sleep(Duration::from_micros(500));
        }
    }
}

fn finger(at: usize) -> f32 {
    let there = (at % 60) as f32 / 60.;
    0.7 - FAR * (1. - (there * 2. - 1.).abs())
}

fn measure(cx: &mut TestAppContext, phones: usize, names: [&'static str; 2]) {
    let mut desk = desk(cx, phones);
    let [kept, anew] = names.map(Frames::new);
    let (mut kept, mut anew) = (kept, anew);
    let mut ready = Frames::new(match phones {
        1 => "picture_taken_to_ready_1_phone",
        _ => "picture_taken_to_ready_4_phones",
    });
    desk.touch(Phase::Down, finger(0));
    desk.settle();
    for at in 1..=FRAMES * 2 {
        desk.touch(Phase::Move, finger(at));
        desk.wait_for_new_pictures();
        let screens = desk.screens.clone();
        for screen in &screens {
            let age = screen.read_with(desk.cx, |screen, _| screen.age_of_the_newest());
            ready.took.extend(age);
        }
        let all = at % 2 == 0;
        let frames = if all { &mut anew } else { &mut kept };
        let started = Instant::now();
        desk.cx.update(|window, cx| {
            for screen in &screens {
                screen.update(cx, |_, cx| cx.notify());
            }
            if all {
                window.refresh();
            }
        });
        frames.took.push(started.elapsed());
        desk.cx.run_until_parked();
    }
    desk.touch(Phase::Up, finger(0));
    ready.report();
    anew.report();
    within_budget(kept.report(), "a live screen beside a full chat");
}

#[gpui_kit::test]
#[ignore = "a measurement: cargo test -p ade-ui --release --test perf -- --ignored --nocapture"]
fn one_live_screen_beside_a_full_chat(cx: &mut TestAppContext) {
    measure(
        cx,
        1,
        [
            "live_1_phone_columns_kept",
            "live_1_phone_everything_drawn_anew",
        ],
    );
}

#[gpui_kit::test]
#[ignore = "a measurement: cargo test -p ade-ui --release --test perf -- --ignored --nocapture"]
fn four_live_screens_beside_a_full_chat(cx: &mut TestAppContext) {
    measure(
        cx,
        4,
        [
            "live_4_phones_columns_kept",
            "live_4_phones_everything_drawn_anew",
        ],
    );
}

struct Beside {
    phone: DemoPhone,
    pictures: watch::Receiver<Option<Arc<Picture>>>,
    _awake: Awake,
}

impl Beside {
    fn new() -> Self {
        let mut phone = DemoPhone::default();
        phone.tap(&Target::Point { x: 200, y: 625 }).unwrap();
        let live = phone.live().unwrap();
        let mut beside = Self {
            phone,
            pictures: live.pictures(),
            _awake: live.keep_awake(),
        };
        for _ in 0..4 {
            beside.draws();
        }
        beside
    }

    fn draws(&mut self) -> Duration {
        let number = |shown: &Option<Arc<Picture>>| shown.as_ref().map(|it| it.number);
        let before = number(&self.pictures.borrow());
        let asked = Instant::now();
        self.phone.swipe((200, 440), (200, 439)).unwrap();
        while number(&self.pictures.borrow()) == before {
            assert!(asked.elapsed() < Duration::from_secs(5), "nothing drawn");
            std::thread::sleep(Duration::from_micros(200));
        }
        let drawn = self.pictures.borrow().as_ref().map(|it| it.taken);
        drawn.unwrap().saturating_duration_since(asked)
    }
}

#[gpui_kit::test]
fn a_moved_finger_is_seen_in_the_picture_well_within_150_ms(cx: &mut TestAppContext) {
    let mut desk = desk(cx, 1);
    let screen = desk.screens[0].clone();
    let mut delay = Frames::new("hand_to_painted_picture_demo_phone");
    let mut phone = Frames::new("hand_to_drawn_picture_demo_phone");
    let mut usta = Frames::new("drawn_to_painted_picture_demo_phone");
    let mut alone = Frames::new("a_picture_of_another_demo_phone_beside");
    let mut beside = Beside::new();
    desk.touch(Phase::Down, finger(0));
    desk.settle();
    for at in 1..=120 {
        std::thread::sleep(Duration::from_millis(9 + (at as u64 * 5) % 13));
        alone.took.push(beside.draws());
        desk.cx.run_until_parked();
        let before = screen.read_with(desk.cx, |screen, _| screen.number());
        let sent = Instant::now();
        desk.touch(Phase::Move, finger(at));
        while screen.read_with(desk.cx, |screen, _| screen.number()) == before {
            assert!(sent.elapsed() < Duration::from_secs(5), "nothing moved");
            std::thread::sleep(Duration::from_micros(200));
            desk.cx.run_until_parked();
        }
        let took = sent.elapsed();
        let shown = screen.read_with(desk.cx, |screen, _| screen.last_picture());
        let by_the_phone = shown.unwrap().taken().saturating_duration_since(sent);
        phone.took.push(by_the_phone);
        usta.took.push(took.saturating_sub(by_the_phone));
        delay.took.push(took);
    }
    alone.report();
    phone.report();
    usta.report();
    let p95 = delay.report();
    assert!(p95 < Duration::from_millis(150), "took {p95:?}");
}
