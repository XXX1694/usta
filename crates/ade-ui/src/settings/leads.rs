use gpui_kit::prelude::*;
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

    fn comes_into_sight(&self, chapter: Chapter, window: &mut Window, cx: &mut App) {
        let page = window.current_view();
        let anchor = match chapter {
            Chapter::Usage => &self.usage,
            Chapter::Usta => &self.usta,
        };
        anchor.scroll_to(window, cx);
        window.on_next_frame(move |_, cx| cx.notify(page));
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
                    to: Some(to).filter(|_| !is_counted),
                    stands_at: None,
                };
            });
            self.comes_into_sight(to, window, cx);
            return;
        }
        let Led { to, stands_at } = *led.read(cx);
        let Some(to) = to else {
            return;
        };
        let offset = scroll.offset();
        let was_moved = stands_at.is_some_and(|stands_at| stands_at != offset);
        led.update(cx, |led, _| {
            led.stands_at = Some(offset);
            if was_moved || is_counted {
                led.to = None;
            }
        });
        if is_counted && !was_moved {
            self.comes_into_sight(to, window, cx);
        }
    }
}
