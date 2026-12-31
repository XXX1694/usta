use gpui_kit::{App, Entity, Pixels, ScrollHandle, Window};

use super::chapters::{Chapter, Lead};
use super::index::Index;
use super::usage;
use crate::cockpit::Cockpit;
use crate::ids;

#[derive(Default)]
struct Led {
    to: Option<Chapter>,
    stands_at: Option<Pixels>,
}

fn comes_into_sight(
    index: &Entity<Index>,
    chapter: Chapter,
    (led, scroll): (&Entity<Led>, &ScrollHandle),
    window: &mut Window,
    cx: &mut App,
) {
    let page = window.current_view();
    let anchor = index.update(cx, |index, _| {
        index.leads_to(chapter);
        index.place(chapter).map(|place| place.anchor().clone())
    });
    let Some(anchor) = anchor else {
        return;
    };
    anchor.scroll_to(window, cx);
    let (led, scroll) = (led.clone(), scroll.clone());
    window.on_next_frame(move |_, cx| {
        led.update(cx, |led, _| led.stands_at = Some(scroll.offset().y));
        cx.notify(page);
    });
}

pub(super) fn follow(
    index: &Entity<Index>,
    cockpit: &Entity<Cockpit>,
    scroll: &ScrollHandle,
    window: &mut Window,
    cx: &mut App,
) {
    let led = window.use_keyed_state(ids::SETTINGS_LED, cx, |_, _| Led::default());
    let is_counted = usage::is_counted(cockpit, window, cx);
    match cockpit.update(cx, |cockpit, _| cockpit.leads_to()) {
        Some(Lead::To(to)) => {
            led.update(cx, |led, _| {
                *led = Led {
                    to: (!is_counted).then_some(to),
                    stands_at: None,
                };
            });
            let whole = index.clone();
            window.defer(cx, move |window, cx| {
                whole.update(cx, |index, cx| index.seeks_nothing(window, cx));
            });
            return comes_into_sight(index, to, (&led, scroll), window, cx);
        }
        Some(Lead::Search) => {
            let asked = index.clone();
            return window.defer(cx, move |window, cx| {
                asked.update(cx, |index, cx| index.takes_the_keyboard(window, cx));
            });
        }
        None => {}
    }
    let Led { to, stands_at } = *led.read(cx);
    let Some(to) = to.filter(|_| is_counted) else {
        return;
    };
    led.update(cx, |led, _| led.to = None);
    if stands_at.is_none_or(|stands_at| stands_at == scroll.offset().y) {
        comes_into_sight(index, to, (&led, scroll), window, cx);
    }
}
