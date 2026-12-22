#![allow(clippy::unwrap_used, clippy::expect_used)]

mod agents;
mod desk;

use std::time::Duration;

use ade_devices::live::{
    Act, Button, Key, Modifiers as Held, Pace, Phase, Picture, Place, Press, Source, State, Turn,
};
use ade_ui::glass::Way;
use ade_ui::ids;
use gpui_kit::test::TestWindowExt;
use gpui_kit::{
    Modifiers, MouseButton, ScrollDelta, ScrollEvent, TestAppContext, TouchPhase, point, px, size,
};

use desk::{KEY, PHONE, grip, phone, picture, set, touches};

#[gpui_kit::test]
fn a_press_a_drag_and_a_lift_reach_the_device_where_they_are_seen(cx: &mut TestAppContext) {
    let mut set = phone(cx);
    let none = Modifiers::none();
    let (from, to) = (set.at(0.5, 0.8), set.at(0.5, 0.3));
    set.cx.simulate_mouse_down(from, MouseButton::Left, none);
    set.cx.simulate_mouse_move(to, MouseButton::Left, none);
    assert_eq!(set.dots(), 1);
    set.cx.simulate_mouse_up(to, MouseButton::Left, none);
    assert_eq!(
        touches(&set.acts(3)),
        [
            (Phase::Down, 0.5, 0.8),
            (Phase::Move, 0.5, 0.3),
            (Phase::Up, 0.5, 0.3)
        ]
    );
    set.cx.executor().advance_clock(Duration::from_millis(400));
    set.draw();
    assert_eq!(set.dots(), 0, "the dot goes after the lift");
}

#[gpui_kit::test]
fn a_finger_is_lifted_at_the_edge_and_cancelled_when_the_window_goes_away(cx: &mut TestAppContext) {
    let mut set = phone(cx);
    let none = Modifiers::none();
    let (from, outside) = (set.at(0.5, 0.5), set.at(0.5, -0.2));
    set.cx.simulate_mouse_down(from, MouseButton::Left, none);
    set.cx.simulate_mouse_move(outside, MouseButton::Left, none);
    set.cx.simulate_mouse_up(outside, MouseButton::Left, none);
    assert_eq!(
        touches(&set.acts(2)),
        [(Phase::Down, 0.5, 0.5), (Phase::Up, 0.5, 0.)]
    );

    set.cx.update(|window, _| window.activate_window());
    set.cx.run_until_parked();
    set.cx.simulate_mouse_down(from, MouseButton::Left, none);
    set.cx.deactivate_window();
    set.cx.run_until_parked();
    set.cx.simulate_mouse_up(from, MouseButton::Left, none);
    assert_eq!(
        touches(&set.acts(2)),
        [(Phase::Down, 0.5, 0.5), (Phase::Cancel, 0.5, 0.5)]
    );

    let bezel = set.picture().origin - point(px(3.), px(-80.));
    set.cx.simulate_click(bezel, none);
    set.draw();
    assert!(
        set.acts.lock().unwrap().is_empty(),
        "the bezel is not glass"
    );
}

#[gpui_kit::test]
fn option_brings_a_second_finger_that_mirrors_the_first(cx: &mut TestAppContext) {
    let mut set = phone(cx);
    let option = Modifiers {
        alt: true,
        ..Modifiers::none()
    };
    let over = set.at(0.25, 0.25);
    set.cx.simulate_mouse_move(over, None, option);
    assert_eq!(set.dots(), 2);
    set.cx.simulate_mouse_down(over, MouseButton::Left, option);
    let closer = set.at(0.4, 0.4);
    set.cx
        .simulate_mouse_move(closer, MouseButton::Left, option);
    set.cx.simulate_mouse_up(closer, MouseButton::Left, option);
    let acts = set.acts(3);
    let seconds: Vec<Place> = acts
        .iter()
        .filter_map(|act| match act {
            Act::Touch(touch) => touch.second,
            _ => None,
        })
        .collect();
    assert_eq!(seconds.len(), 3);
    assert!((seconds[0].x - 0.75).abs() < 0.01 && (seconds[0].y - 0.75).abs() < 0.01);
    assert!((seconds[1].x - 0.6).abs() < 0.01);

    let both = Modifiers {
        shift: true,
        ..option
    };
    set.cx.simulate_mouse_move(over, None, option);
    let aside = set.at(0.35, 0.25);
    set.cx.simulate_mouse_move(aside, None, both);
    set.cx.simulate_mouse_down(aside, MouseButton::Left, both);
    set.cx.simulate_mouse_up(aside, MouseButton::Left, both);
    let acts = set.acts(2);
    let Act::Touch(down) = &acts[0] else {
        panic!("no touch");
    };
    let second = down.second.expect("two fingers");
    assert!(
        (second.x - 0.85).abs() < 0.01,
        "both move the same way: {second:?}"
    );
}

#[gpui_kit::test]
fn the_keyboard_types_into_the_device_until_escape(cx: &mut TestAppContext) {
    let mut set = phone(cx);
    set.cx.simulate_keystrokes("a");
    set.draw();
    assert!(
        set.acts.lock().unwrap().is_empty(),
        "nobody chose the screen"
    );

    let middle = set.at(0.5, 0.5);
    set.cx.simulate_click(middle, Modifiers::none());
    set.acts(2);
    set.cx.simulate_input("Привет, Usta");
    set.cx.simulate_keystrokes("enter backspace left tab cmd-a");
    let mut typed = String::new();
    let mut pressed = Vec::new();
    set.wait_for("the last key", |set| {
        let acts = set.acts.lock().unwrap();
        matches!(acts.last(), Some(Act::Press(press)) if press.with.command)
    });
    for act in set.acts(1) {
        match act {
            Act::Text(text) => typed.push_str(&text),
            Act::Press(press) => pressed.push(press),
            other => panic!("{other:?}"),
        }
    }
    assert_eq!(typed, "Привет, Usta");
    let all = Press {
        key: Key::Letter('a'),
        with: Held {
            command: true,
            ..Held::default()
        },
    };
    let plain = [Key::Enter, Key::Backspace, Key::Left, Key::Tab].map(Press::plain);
    assert_eq!(pressed[..4], plain);
    assert_eq!(pressed[4], all);

    set.cx.simulate_keystrokes("escape b");
    set.draw();
    std::thread::sleep(Duration::from_millis(30));
    assert!(
        set.acts.lock().unwrap().is_empty(),
        "escape leaves the screen first"
    );
}

#[gpui_kit::test]
fn a_scroll_over_the_picture_drags_with_the_devices_own_inertia(cx: &mut TestAppContext) {
    let mut set = phone(cx);
    let middle = set.at(0.5, 0.5);
    let by = set.picture().size.height * 0.1;
    let mut roll = |phase, by| {
        set.cx.simulate_event(ScrollEvent {
            position: middle,
            delta: ScrollDelta::Pixels(point(px(0.), by)),
            touch_phase: phase,
            ..ScrollEvent::default()
        });
        std::thread::sleep(Duration::from_millis(12));
    };
    roll(TouchPhase::Started, px(0.));
    roll(TouchPhase::Moved, by);
    roll(TouchPhase::Moved, by);
    roll(TouchPhase::Ended, px(0.));
    roll(TouchPhase::Moved, by);
    let acts = touches(&set.acts(4));
    assert_eq!(
        acts[..2],
        [(Phase::Down, 0.5, 0.5), (Phase::Move, 0.5, 0.51)]
    );
    assert_eq!(
        acts[acts.len() - 2..],
        [(Phase::Move, 0.5, 0.71), (Phase::Up, 0.5, 0.71)],
        "past the slop, then the whole way of the wheel"
    );
}

#[gpui_kit::test]
fn the_state_is_said_plainly_and_restart_reaches_the_source(cx: &mut TestAppContext) {
    let source = Source::instead("Screenshots", "The stream needs Xcode.", grip());
    let mut set = set(cx, source, Way::Best);
    set.feed
        .say(State::Starting("Booting iPhone 17 Pro".to_owned()));
    assert!(
        set.sees(ids::live_source(KEY)),
        "the second best source is named"
    );
    assert!(
        !set.sees(ids::live_button(KEY, "home")),
        "nothing to press yet"
    );
    set.show(picture(PHONE));
    assert!(set.sees(ids::live_button(KEY, "home")));
    assert!(set.sees(ids::live_button(KEY, "turn")));
    assert!(!set.sees(ids::live_button(KEY, "recents")));

    set.feed.say(State::Lost {
        why: "The simulator was shut down.".to_owned(),
        retrying: false,
    });
    assert!(set.sees(ids::live_restart(KEY)));
    let middle = set.at(0.5, 0.1);
    set.cx.simulate_click(middle, Modifiers::none());
    set.cx
        .update(|window, cx| window.click(ids::live_restart(KEY), cx));
    assert_eq!(set.feed.wish().restarts, 1);
    assert!(
        set.acts.lock().unwrap().is_empty(),
        "a lost screen takes no touch"
    );

    set.live.close();
    assert!(!set.sees(ids::live_restart(KEY)));
}

#[gpui_kit::test]
fn a_picture_that_cannot_be_drawn_is_said_in_the_strip_until_one_can(cx: &mut TestAppContext) {
    let mut set = phone(cx);
    assert!(!set.sees(ids::live_unpainted(KEY)));
    set.feed.show(Picture {
        size: (PHONE.0, PHONE.1 * 2),
        ..picture(PHONE)
    });
    set.wait_for("the trouble", |set| set.sees(ids::live_unpainted(KEY)));
    set.show(picture(PHONE));
    set.wait_for("the end of it", |set| !set.sees(ids::live_unpainted(KEY)));
    assert!(set.sees(ids::live_state(KEY)));
}

#[gpui_kit::test]
fn a_better_source_can_be_asked_for_again_while_another_stands_in(cx: &mut TestAppContext) {
    let source = Source::instead("AXe", "The stream stopped.", grip());
    let mut set = set(cx, source.clone(), Way::Best);
    set.show(picture(PHONE));
    let again = ids::live_button(KEY, "again");
    assert!(!set.sees(again.clone()), "a restart would change nothing");
    set.feed.work_through(source.until_a_restart());
    assert!(set.sees(again.clone()));
    set.cx.update(|window, cx| window.click(again, cx));
    assert_eq!(set.feed.wish().restarts, 1);
}

#[gpui_kit::test]
fn a_slow_start_is_said_and_takes_touches(cx: &mut TestAppContext) {
    let mut set = phone(cx);
    set.feed.is_slow_for(Duration::from_secs(20));
    let told = set.live.status().borrow().time_slow();
    assert!(told.is_some_and(|left| left > Duration::from_secs(19)));
    let middle = set.at(0.5, 0.5);
    set.cx.simulate_click(middle, Modifiers::none());
    assert_eq!(set.acts(2).len(), 2);
    set.feed.is_slow_for(Duration::ZERO);
    assert_eq!(set.live.status().borrow().time_slow(), None);
}

#[gpui_kit::test]
fn the_buttons_of_the_device_are_pressed_beside_it(cx: &mut TestAppContext) {
    let mut set = phone(cx);
    set.cx
        .update(|window, cx| window.click(ids::live_button(KEY, "home"), cx));
    set.cx
        .update(|window, cx| window.click(ids::live_button(KEY, "turn"), cx));
    let acts = set.acts(2);
    assert_eq!(acts[0], Act::Button(Button::Home));
    assert!(matches!(acts[1], Act::Turn(_)));
}

fn never_stretched(cx: &mut TestAppContext, way: Way) {
    let mut set = set(cx, Source::best("A stream", grip()), way);
    set.show(picture(PHONE));
    for width in (200..900).step_by(77) {
        set.cx.simulate_resize(size(px(width as f32), px(640.)));
        set.draw();
        let shown = set.picture().size;
        let wanted = shown.width * (PHONE.1 as f32 / PHONE.0 as f32);
        assert!((wanted - shown.height).abs() < px(3.), "{width}: {shown:?}");
    }
    set.show(picture(PHONE).turned(Turn::Quarter));
    let shown = set.picture().size;
    assert!(shown.width > shown.height, "{shown:?}");
}

#[gpui_kit::test]
fn a_picture_is_never_stretched_while_the_room_changes_or_the_device_turns(
    cx: &mut TestAppContext,
) {
    never_stretched(cx, Way::Best);
}

#[gpui_kit::test]
fn without_metal_the_picture_keeps_its_shape_too(cx: &mut TestAppContext) {
    never_stretched(cx, Way::Plain);
}

#[gpui_kit::test]
fn a_screen_nobody_sees_lets_the_source_rest(cx: &mut TestAppContext) {
    let mut set = phone(cx);
    assert_eq!(set.feed.wish().pace, Pace::Full);
    let screen = set.screen.clone();
    let middle = set.at(0.5, 0.5);
    set.cx
        .simulate_mouse_down(middle, MouseButton::Left, Modifiers::none());
    set.cx.update(|window, cx| {
        screen.update(cx, |screen, cx| screen.watch(false, window, cx));
    });
    assert_eq!(set.feed.wish().pace, Pace::Paused);
    assert_eq!(touches(&set.acts(2))[1].0, Phase::Cancel);
}
