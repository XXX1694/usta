use std::sync::Arc;
use std::time::Duration;

use ade_devices::live::{AFTER_A_TOUCH, Area};
use ade_mcp::{Act, Caller, Deed, News};
use ade_ui::ids;
use gpui_kit::test::TestWindowExt;
use gpui_kit::{Modifiers, TestAppContext};
use tokio::sync::broadcast::{Sender, channel};

use crate::desk::{KEY, Set, phone};

const FRAME: Duration = Duration::from_millis(16);
const SCREEN: &str = "ios:phone";

fn told(set: &mut Set<'_>, kept: usize) -> Sender<News> {
    let (told, news) = channel(kept);
    set.screen
        .update(set.cx, |screen, cx| screen.hear_agents(SCREEN, news, cx));
    told
}

fn tap(id: u64, screen: &str, agent: Option<&str>) -> News {
    News::Began(Arc::new(Act {
        id,
        screen: screen.to_owned(),
        by: Caller {
            agent: agent.map(str::to_owned),
            kind: agent.map(str::to_owned),
        },
        proven: true,
        deed: Deed::Tap,
        area: Some(Area {
            left: 0.1,
            top: 0.7,
            width: 0.8,
            height: 0.06,
        }),
        words: format!("Tap {id}"),
    }))
}

impl Set<'_> {
    fn words(&mut self) -> Vec<String> {
        self.cx.run_until_parked();
        let cursors = self
            .screen
            .read_with(self.cx, |screen, _| screen.cursors().clone());
        cursors.update(self.cx, |cursors, cx| cursors.words(cx))
    }

    fn frames(&mut self, count: usize) -> usize {
        (0..count)
            .map(|_| {
                self.cx.executor().advance_clock(FRAME);
                self.cx.run_until_parked();
                self.cx.update(|window, cx| window.simulate_next_frame(cx))
            })
            .sum()
    }

    fn is_held(&self) -> bool {
        self.live.hold().is_held()
    }

    fn click(&mut self, button: &str) {
        self.draw();
        let button = ids::live_button(KEY, button);
        self.cx.update(|window, cx| window.click(button, cx));
        self.draw();
    }
}

#[gpui_kit::test]
fn a_screen_shows_the_acts_that_happen_on_it_and_comes_to_rest(cx: &mut TestAppContext) {
    let mut set = phone(cx);
    let told = told(&mut set, 16);
    set.draw();
    assert_eq!(set.frames(6), 0, "nothing moves before an act");
    told.send(tap(1, "android:other", None)).unwrap();
    assert!(set.words().is_empty(), "that was another screen");

    told.send(tap(2, SCREEN, Some("qa"))).unwrap();
    assert_eq!(set.words(), ["Tap 2"]);
    set.draw();
    assert!(set.frames(6) > 0, "the cursor travels");
    set.frames(60);
    assert_eq!(set.frames(30), 0, "a long call is waited for in peace");
    told.send(News::Landed { act: 2 }).unwrap();
    set.frames(200);
    assert!(set.words().is_empty());
    set.frames(400);
    assert_eq!(set.frames(30), 0, "no frame is asked for at rest");
    assert_eq!(set.dots(), 0, "the person's dots stay the person's");
}

#[gpui_kit::test]
fn a_view_that_fell_behind_forgets_instead_of_guessing(cx: &mut TestAppContext) {
    let mut set = phone(cx);
    let told = told(&mut set, 2);
    told.send(tap(1, SCREEN, None)).unwrap();
    assert_eq!(set.words(), ["Tap 1"]);
    for _ in 0..6 {
        told.send(News::Landed { act: 1 }).unwrap();
    }
    assert!(set.words().is_empty());
    told.send(tap(2, SCREEN, None)).unwrap();
    assert_eq!(set.words(), ["Tap 2"]);
}

#[gpui_kit::test]
fn the_person_takes_the_screen_over_and_gives_it_back(cx: &mut TestAppContext) {
    let mut set = phone(cx);
    assert!(
        set.sees(ids::live_holder(KEY)),
        "it is always said who has it"
    );
    assert!(!set.is_held());
    set.click("hold");
    assert!(set.is_held());
    assert!(set.sees(ids::live_holder(KEY)));
    set.click("hold");
    assert!(!set.is_held());
}

#[gpui_kit::test]
fn a_touch_and_a_key_of_the_person_take_the_screen(cx: &mut TestAppContext) {
    let mut set = phone(cx);
    let over = set.at(0.5, 0.4);
    set.cx.simulate_mouse_move(over, None, Modifiers::none());
    assert!(!set.is_held(), "looking is not taking");
    set.cx.simulate_click(over, Modifiers::none());
    let left = set.live.hold().time_left().unwrap();
    assert!(left > AFTER_A_TOUCH / 2 && left <= AFTER_A_TOUCH);
    set.live.hold().give_back();
    set.cx.simulate_input("a");
    set.acts(3);
    assert!(set.is_held());
}

#[gpui_kit::test]
fn two_agents_are_seen_at_once(cx: &mut TestAppContext) {
    let mut set = phone(cx);
    let told = told(&mut set, 16);
    told.send(tap(1, SCREEN, Some("qa"))).unwrap();
    told.send(tap(2, SCREEN, Some("design"))).unwrap();
    assert_eq!(set.words(), ["Tap 1", "Tap 2"]);
    let who = set.screen.read_with(set.cx, |screen, cx| {
        screen.cursors().read(cx).who().cloned()
    });
    assert_eq!(who.and_then(|who| who.agent).as_deref(), Some("design"));
}
