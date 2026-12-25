use gpui_kit::{App, Entity, Pixels, Point, ScrollAnchor, ScrollHandle, Window};

use super::usage;
use crate::cockpit::{Chapter, Cockpit};
use crate::ids;

#[derive(Default)]
struct Led {
    to: Option<Chapter>,
    stands_at: Option<Point<Pixels>>,
}

pub(super) struct Anchors {
    pub(super) usage: ScrollAnchor,
    pub(super) usta: ScrollAnchor,
}

impl Anchors {
    pub(super) fn of(scroll: &ScrollHandle, window: &mut Window, cx: &mut App) -> Self {
        let [usage, usta] = [ids::SETTINGS_USAGE_CHAPTER, ids::SETTINGS_USTA_CHAPTER].map(|id| {
            let anchor =
                window.use_keyed_state(id, cx, |_, _| ScrollAnchor::for_handle(scroll.clone()));
            anchor.read(cx).clone()
        });
        Self { usage, usta }
    }

    fn comes_into_sight(
        &self,
        chapter: Chapter,
        (led, scroll): (&Entity<Led>, &ScrollHandle),
        window: &mut Window,
        cx: &mut App,
    ) {
        let page = window.current_view();
        let anchor = match chapter {
            Chapter::Usage => &self.usage,
            Chapter::Usta => &self.usta,
        };
        anchor.scroll_to(window, cx);
        let (led, scroll) = (led.clone(), scroll.clone());
        window.on_next_frame(move |_, cx| {
            led.update(cx, |led, _| led.stands_at = Some(scroll.offset()));
            cx.notify(page);
        });
    }

    pub(super) fn follow(
        &self,
        cockpit: &Entity<Cockpit>,
        scroll: &ScrollHandle,
        window: &mut Window,
        cx: &mut App,
    ) {
        let led = window.use_keyed_state(ids::SETTINGS_LED, cx, |_, _| Led::default());
        let is_counted = usage::is_counted(cockpit, window, cx);
        if let Some(to) = cockpit.update(cx, |cockpit, _| cockpit.leads_to()) {
            led.update(cx, |led, _| {
                *led = Led {
                    to: (!is_counted).then_some(to),
                    stands_at: None,
                };
            });
            self.comes_into_sight(to, (&led, scroll), window, cx);
            return;
        }
        let Led { to, stands_at } = *led.read(cx);
        let Some(to) = to.filter(|_| is_counted) else {
            return;
        };
        led.update(cx, |led, _| led.to = None);
        if stands_at.is_none_or(|stands_at| stands_at == scroll.offset()) {
            self.comes_into_sight(to, (&led, scroll), window, cx);
        }
    }
}
