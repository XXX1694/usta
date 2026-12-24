use std::cell::RefCell;
use std::rc::Rc;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use ade_devices::live::{Act, Button, Feed, Grip, Live, Memory, Phase, Picture, Source};
use ade_ui::glass::{self, Glass, Screen, Way};
use gpui_kit::base::Root;
use gpui_kit::test::TestWindowExt;
use gpui_kit::{
    AppContext as _, Bounds, Entity, Pixels, Point, TestAppContext, VisualTestContext, point, px,
    size,
};

use crate::support::closing::closes_with_the_test;

pub const KEY: &str = "phone";
pub const PHONE: (u32, u32) = (120, 260);

pub struct Set<'a> {
    pub live: Live,
    pub feed: Feed,
    pub screen: Entity<Screen>,
    pub acts: Arc<Mutex<Vec<Act>>>,
    pub cx: &'a mut VisualTestContext,
}

pub fn grip() -> Grip {
    Grip {
        fingers: 2,
        types: true,
        turns: true,
        buttons: vec![Button::Home, Button::Lock],
        ..Grip::default()
    }
}

pub fn picture(size: (u32, u32)) -> Picture {
    let stride = size.0 as usize * 4;
    let memory = Memory::blank(stride * size.1 as usize).unwrap();
    Picture::rgba(Arc::new(memory), size, stride).unwrap()
}

pub fn bright(size: (u32, u32)) -> Picture {
    let stride = size.0 as usize * 4;
    let mut memory = Memory::blank(stride * size.1 as usize).unwrap();
    memory.bytes_mut().fill(u8::MAX);
    Picture::rgba(Arc::new(memory), size, stride).unwrap()
}

pub fn set(cx: &mut TestAppContext, source: Source, way: Way) -> Set<'_> {
    cx.executor().allow_parking();
    cx.update(|cx| {
        gpui_kit::init(cx);
        glass::bind_keys(cx);
    });
    let acts = Arc::new(Mutex::new(Vec::new()));
    let taken = Arc::clone(&acts);
    let (live, feed) = Live::open("A phone", source, move |act, _| {
        taken.lock().unwrap().push(act);
        Ok(())
    });
    let built = Rc::new(RefCell::new(None));
    let (slot, shown) = (Rc::clone(&built), live.clone());
    let (_, cx) = cx.add_window_view(move |window, cx| {
        let glass = Glass::through(way);
        let screen = cx.new(|cx| Screen::new(KEY, "ios", shown, &glass, window, cx));
        screen.update(cx, |screen, cx| screen.watch(true, window, cx));
        *slot.borrow_mut() = Some(screen.clone());
        Root::new(screen, window, cx)
    });
    closes_with_the_test(cx);
    let screen = built.borrow_mut().take().unwrap();
    cx.simulate_resize(size(px(400.), px(700.)));
    Set {
        live,
        feed,
        screen,
        acts,
        cx,
    }
}

pub fn phone(cx: &mut TestAppContext) -> Set<'_> {
    let mut set = set(cx, Source::best("A stream", grip()), Way::Best);
    set.show(picture(PHONE));
    set
}

impl Set<'_> {
    pub fn draw(&mut self) {
        self.cx.run_until_parked();
        self.cx.update(|window, cx| window.render_frame(cx));
    }

    pub fn wait_for(&mut self, what: &str, done: impl Fn(&mut Self) -> bool) {
        let deadline = Instant::now() + Duration::from_secs(10);
        loop {
            self.draw();
            if done(self) {
                return;
            }
            assert!(Instant::now() < deadline, "timed out waiting for {what}");
            std::thread::sleep(Duration::from_millis(3));
        }
    }

    pub fn show(&mut self, picture: Picture) {
        let before = self.number();
        self.feed.show(picture);
        self.wait_for("the picture", |set| set.number() > before);
    }

    pub fn number(&self) -> Option<u64> {
        self.screen.read_with(self.cx, |screen, _| screen.number())
    }

    pub fn picture(&self) -> Bounds<Pixels> {
        let bounds = self
            .screen
            .read_with(self.cx, |screen, _| screen.picture_bounds());
        bounds.expect("the screen was laid out")
    }

    pub fn at(&self, x: f32, y: f32) -> Point<Pixels> {
        let bounds = self.picture();
        bounds.origin + point(bounds.size.width * x, bounds.size.height * y)
    }

    pub fn acts(&mut self, count: usize) -> Vec<Act> {
        self.wait_for("the acts", |set| set.acts.lock().unwrap().len() >= count);
        std::mem::take(&mut *self.acts.lock().unwrap())
    }

    pub fn dots(&self) -> usize {
        self.screen.read_with(self.cx, |screen, cx| {
            screen.touches().read(cx).shown().len()
        })
    }

    pub fn sees(&mut self, id: gpui_kit::ElementId) -> bool {
        self.draw();
        self.cx.update(|window, _| window.try_find(id).is_some())
    }
}

pub fn touches(acts: &[Act]) -> Vec<(Phase, f32, f32)> {
    let hundredths = |share: f32| (share * 100.).round() / 100.;
    acts.iter()
        .filter_map(|act| match act {
            Act::Touch(touch) => Some((
                touch.phase,
                hundredths(touch.first.x),
                hundredths(touch.first.y),
            )),
            _ => None,
        })
        .collect()
}
