use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

use ade_devices::live::{Area, Phase};
use ade_devices::{Node, Sketch, Spot};
use ade_ui::glass::Pointed;
use ade_ui::ids;
use ade_words::{Tongue, here};
use gpui_kit::test::TestWindowExt;
use gpui_kit::{Modifiers, ScrollDelta, ScrollEvent, TestAppContext, TouchPhase, point, px, size};

use super::desk::{KEY, PHONE, Set, bright, phone, touches};

const TITLE: Area = Area {
    left: 0.1,
    top: 0.1,
    width: 0.5,
    height: 0.05,
};
const PAY: Area = Area {
    left: 0.1,
    top: 0.6,
    width: 0.8,
    height: 0.1,
};

const ADDRESS: &str = "Where the courier brings it";

fn sketch() -> Sketch {
    with_a_field(None)
}

fn with_a_field(top: Option<f32>) -> Sketch {
    with_a_field_called("Password", top)
}

fn with_a_field_called(called: &'static str, top: Option<f32>) -> Sketch {
    let node = |role: &str, name: &str| Node {
        name: name.to_owned(),
        reference: name.to_owned(),
        ..Node::new(role)
    };
    let tree = Node {
        children: vec![
            node("heading", "Cart"),
            node("button", "Pay"),
            node("textbox", called),
        ],
        ..Node::new("screen")
    };
    Sketch::of(&tree, |node| match node.name.as_str() {
        "Cart" => Some(Spot::from(TITLE)),
        "Pay" => Some(Spot::from(PAY)),
        name if name == called => top.map(|top| Spot::from(Area { top, ..TITLE })),
        _ => None,
    })
}

#[derive(Clone, Default)]
struct Heard {
    names: Arc<Mutex<Vec<String>>>,
    hidden: Arc<Mutex<Option<f32>>>,
    overs: Arc<AtomicUsize>,
    reads: Arc<AtomicUsize>,
}

impl Heard {
    fn names(&self) -> Vec<String> {
        self.names.lock().unwrap().clone()
    }

    fn reads(&self) -> usize {
        self.reads.load(Ordering::SeqCst)
    }
}

impl Set<'_> {
    fn learns_to_point(&mut self) -> Heard {
        self.learns_to_point_with(|_| sketch())
    }

    fn learns_to_point_with(
        &mut self,
        read: impl Fn(usize) -> Sketch + Send + Sync + 'static,
    ) -> Heard {
        let heard = Heard::default();
        let (told, reads) = (heard.clone(), Arc::clone(&heard.reads));
        let screen = self.screen.clone();
        self.cx.update(|_, cx| {
            let pointing = screen.read(cx).pointing().clone();
            pointing.update(cx, |pointing, _| {
                pointing.reads_with(Arc::new(move || {
                    Ok(read(reads.fetch_add(1, Ordering::SeqCst)))
                }));
            });
            cx.subscribe(&pointing, move |_, pointed, _| match pointed {
                Pointed::At(pick) => {
                    let name = pick.sketch.part(pick.at).unwrap().name.clone();
                    told.names.lock().unwrap().push(name);
                    let hidden = pick.sketch.parts().iter().find(|part| part.is_private);
                    *told.hidden.lock().unwrap() = hidden.map(|part| part.area.top);
                }
                Pointed::Over => {
                    told.overs.fetch_add(1, Ordering::SeqCst);
                }
            })
            .detach();
        });
        heard
    }

    fn begins_to_point(&mut self) {
        let screen = self.screen.clone();
        self.cx.update(|window, cx| {
            let pointing = screen.read(cx).pointing().clone();
            pointing.update(cx, |pointing, cx| pointing.begins(window, cx));
        });
    }

    fn is_pointing(&mut self) -> bool {
        let screen = self.screen.clone();
        self.cx
            .update(|_, cx| screen.read(cx).pointing().read(cx).is_on())
    }

    fn framed(&mut self) -> Option<String> {
        let screen = self.screen.clone();
        self.cx.update(|_, cx| {
            let pointing = screen.read(cx).pointing().read(cx);
            pointing.part().map(|part| part.name.clone())
        })
    }

    fn hovers(&mut self, x: f32, y: f32) {
        let place = self.at(x, y);
        self.cx.simulate_mouse_move(place, None, Modifiers::none());
        self.draw();
    }
}

fn pointing(cx: &mut TestAppContext) -> (Set<'_>, Heard) {
    pointing_with(cx, |_| sketch())
}

fn pointing_with(
    cx: &mut TestAppContext,
    read: impl Fn(usize) -> Sketch + Send + Sync + 'static,
) -> (Set<'_>, Heard) {
    let mut set = phone(cx);
    let heard = set.learns_to_point_with(read);
    set.begins_to_point();
    set.wait_for("the screen to be read", |set| {
        set.hovers(0.5, 0.65);
        set.framed().is_some()
    });
    (set, heard)
}

#[gpui_kit::test]
fn what_the_pointer_is_over_is_framed_and_a_click_gives_it_and_touches_nothing(
    cx: &mut TestAppContext,
) {
    let (mut set, heard) = pointing(cx);
    assert_eq!(set.framed().as_deref(), Some("Pay"));
    assert!(set.sees(ids::POINTED_LABEL.into()));
    set.hovers(0.3, 0.12);
    assert_eq!(set.framed().as_deref(), Some("Cart"));
    set.hovers(0.5, 0.9);
    assert_eq!(set.framed().as_deref(), Some(""), "the screen itself");
    let pay = set.at(0.5, 0.65);
    set.cx.simulate_click(pay, Modifiers::none());
    set.wait_for("the element", |_| !heard.names().is_empty());
    assert_eq!(heard.names(), ["Pay"]);
    assert!(!set.is_pointing(), "one click, one element");
    assert_eq!(heard.overs.load(Ordering::SeqCst), 1);
    assert!(!set.sees(ids::pointing(KEY)));
    assert!(set.acts.lock().unwrap().is_empty(), "the phone felt it");
}

#[gpui_kit::test]
fn a_chip_begins_where_its_element_begins(cx: &mut TestAppContext) {
    let (mut set, _) = pointing(cx);
    set.draw();
    let element = set.at(PAY.left, PAY.top);
    let chip = set
        .cx
        .update(|window, _| window.find(ids::POINTED_LABEL).bounds());
    let away = (chip.left() - element.x).abs();
    assert!(away <= px(4.), "{chip:?} {element:?}");
    assert!(chip.right() <= set.picture().right(), "{chip:?}");
}

#[gpui_kit::test]
fn a_name_is_whole_beside_a_small_phone_and_its_kind_gives_way(cx: &mut TestAppContext) {
    let (mut set, _) = pointing_with(cx, |_| with_a_field_called(ADDRESS, Some(0.3)));
    let window = size(px(250.), px(320.));
    set.cx.simulate_resize(window);
    set.draw();
    set.hovers(0.3, 0.32);
    assert_eq!(set.framed().as_deref(), Some(ADDRESS));
    set.draw();
    let picture = set.picture();
    let (label, name, kind) = set.cx.update(|window, _| {
        let of = |id: &'static str| window.find(id).bounds();
        (
            of(ids::POINTED_LABEL),
            of(ids::POINTED_NAME),
            of(ids::POINTED_KIND),
        )
    });
    assert!(label.left() >= px(0.), "{label:?} leaves the panel");
    assert!(label.right() <= window.width, "{label:?} leaves the panel");
    assert!(
        label.right() > picture.right(),
        "the phone is too wide here"
    );
    let letters = ADDRESS.len() as f32;
    assert!(name.size.width > px(letters * 6.), "{name:?} is cut");
    assert!(name.right() <= label.right(), "{name:?} {label:?}");
    assert!(kind.right() <= label.right(), "{kind:?} {label:?}");
}

#[gpui_kit::test]
fn that_a_value_is_covered_is_said_whole_beside_any_phone(cx: &mut TestAppContext) {
    let (mut set, _) = pointing_with(cx, |_| with_a_field(Some(0.3)));
    for tongue in Tongue::ALL {
        let _here = here(tongue);
        let mut whole = None;
        for width in [900., 400., 320.] {
            set.cx.simulate_resize(size(px(width), px(320.)));
            set.draw();
            set.hovers(0.3, 0.12);
            set.hovers(0.3, 0.32);
            assert_eq!(set.framed().as_deref(), Some("Password"));
            set.draw();
            let (label, kind) = set.cx.update(|window, _| {
                let of = |id: &'static str| window.find(id).bounds();
                (of(ids::POINTED_LABEL), of(ids::POINTED_KIND))
            });
            let whole = *whole.get_or_insert(kind.size.width);
            assert_eq!(kind.size.width, whole, "{tongue:?} at {width}");
            assert!(kind.right() <= label.right(), "{kind:?} {label:?}");
            let is_inside = label.left() >= px(0.) && label.right() <= px(width);
            assert!(is_inside, "{label:?} leaves the panel at {width}");
        }
    }
}

#[gpui_kit::test]
fn a_click_that_comes_before_the_screen_is_read_is_not_lost(cx: &mut TestAppContext) {
    let mut set = phone(cx);
    let heard = set.learns_to_point();
    let (open, door) = std::sync::mpsc::channel::<()>();
    let door = Mutex::new(door);
    let screen = set.screen.clone();
    set.cx.update(|_, cx| {
        let pointing = screen.read(cx).pointing().clone();
        pointing.update(cx, |pointing, _| {
            pointing.reads_with(Arc::new(move || {
                door.lock().unwrap().recv().ok();
                Ok(sketch())
            }));
        });
    });
    set.begins_to_point();
    let sender = std::thread::spawn(move || {
        std::thread::sleep(std::time::Duration::from_millis(60));
        open.send(()).ok();
    });
    set.cx.update(|window, cx| window.render_frame(cx));
    let pay = set.at(0.5, 0.65);
    set.cx.simulate_click(pay, Modifiers::none());
    set.wait_for("the element", |_| !heard.names().is_empty());
    sender.join().unwrap();
    assert_eq!(heard.names(), ["Pay"]);
    assert!(set.acts.lock().unwrap().is_empty());
}

#[gpui_kit::test]
fn another_picture_takes_the_frame_away_and_is_read_again(cx: &mut TestAppContext) {
    let (mut set, heard) = pointing(cx);
    let before = heard.reads();
    set.show(bright(PHONE));
    assert_eq!(set.framed(), None, "the frame of a screen that is gone");
    set.wait_for("the new screen to be read", |set| {
        set.cx
            .executor()
            .advance_clock(std::time::Duration::from_millis(100));
        set.framed().is_some()
    });
    assert_eq!(heard.reads(), before + 1);
    set.show(bright(PHONE));
    set.cx
        .executor()
        .advance_clock(std::time::Duration::from_secs(2));
    set.draw();
    assert_eq!(
        heard.reads(),
        before + 1,
        "the same picture is not read again"
    );
}

#[gpui_kit::test]
fn the_keyboard_walks_enter_gives_and_escape_leaves(cx: &mut TestAppContext) {
    let (mut set, heard) = pointing(cx);
    set.cx.simulate_keystrokes("up");
    assert_eq!(set.framed().as_deref(), Some(""));
    set.cx.simulate_keystrokes("down");
    assert_eq!(set.framed().as_deref(), Some("Cart"));
    set.cx.simulate_keystrokes("right right");
    assert_eq!(set.framed().as_deref(), Some("Pay"), "the last one stays");
    set.cx.simulate_keystrokes("enter");
    set.wait_for("the element", |_| !heard.names().is_empty());
    assert_eq!(heard.names(), ["Pay"]);
    set.begins_to_point();
    assert!(set.is_pointing());
    set.cx.simulate_keystrokes("escape");
    set.draw();
    assert!(!set.is_pointing());
    assert_eq!(heard.names(), ["Pay"]);
    assert!(
        set.acts.lock().unwrap().is_empty(),
        "no key went to the phone"
    );
}

#[gpui_kit::test]
fn the_wheel_still_scrolls_the_device(cx: &mut TestAppContext) {
    let (mut set, _) = pointing(cx);
    let position = set.at(0.5, 0.65);
    set.cx.simulate_event(ScrollEvent {
        position,
        delta: ScrollDelta::Pixels(point(px(0.), px(-40.))),
        touch_phase: TouchPhase::Started,
        ..ScrollEvent::default()
    });
    let acts = touches(&set.acts(2));
    assert_eq!(acts[0], (Phase::Down, 0.5, 0.65), "a phone has no wheel");
    assert!(acts[1].0 == Phase::Move && acts[1].2 < 0.65, "{acts:?}");
    assert!(set.is_pointing());
}

#[gpui_kit::test]
fn a_field_that_moved_before_the_click_is_covered_where_it_is_now(cx: &mut TestAppContext) {
    let (mut set, heard) = pointing_with(cx, |read| match read {
        0 => with_a_field(Some(0.3)),
        _ => with_a_field(Some(0.34)),
    });
    let pay = set.at(0.5, 0.65);
    set.cx.simulate_click(pay, Modifiers::none());
    set.wait_for("the element", |_| !heard.names().is_empty());
    assert_eq!(heard.names(), ["Pay"]);
    assert_eq!(*heard.hidden.lock().unwrap(), Some(0.34));
    assert_eq!(heard.reads(), 3, "read until two readings agree");
}

#[gpui_kit::test]
fn a_screen_that_never_stands_still_gives_nothing_and_says_so(cx: &mut TestAppContext) {
    let (mut set, heard) =
        pointing_with(cx, |read| with_a_field(Some(0.2 + (read % 2) as f32 * 0.1)));
    let pay = set.at(0.5, 0.65);
    set.cx.simulate_click(pay, Modifiers::none());
    set.wait_for("three more readings", |_| heard.reads() == 4);
    set.draw();
    assert!(heard.names().is_empty());
    assert!(set.is_pointing(), "one more click may do it");
    let line = ids::live_button(KEY, "point-line");
    assert!(set.sees(line));
    set.wait_for("the frame again", |set| {
        set.hovers(0.5, 0.65);
        set.framed().as_deref() == Some("Pay")
    });
}
