use std::cell::Cell;
use std::rc::Rc;

use ade_words as say;
use gpui_kit::component::input::{InputEvent, InputState};
use gpui_kit::component::{ActiveTheme, StyledExt as _, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, App, Context, ElementId, Entity, FocusHandle, Focusable as _, KeyDownEvent, Pixels,
    Role, ScrollAnchor, ScrollHandle, Subscription, TestSupportExt, Window, canvas, div, point,
};

use super::chapters::Chapter;
use super::isle::sheet;
use super::line::Sought;
use super::rows_whole::{Rooms, measured};
use crate::focus::{Keyboard as _, Walk};
use crate::folio::blank;
use crate::surface::chrome_row;
use crate::tokens::{Type, isle, space};
use crate::{ids, tongue};

pub(super) struct Place {
    chapter: Chapter,
    anchor: ScrollAnchor,
    focus: FocusHandle,
    top: Rc<Cell<Option<Pixels>>>,
    scroll: ScrollHandle,
}

impl Place {
    fn of(chapter: Chapter, scroll: &ScrollHandle, cx: &App) -> Self {
        Self {
            chapter,
            anchor: ScrollAnchor::for_handle(scroll.clone()),
            focus: cx.focus_handle(),
            top: Rc::default(),
            scroll: scroll.clone(),
        }
    }

    pub(super) fn heading(&self) -> ElementId {
        (ElementId::from(self.chapter.island()), "heading").into()
    }

    pub(super) fn anchor(&self) -> &ScrollAnchor {
        &self.anchor
    }

    pub(super) fn focus(&self) -> &FocusHandle {
        &self.focus
    }

    pub(super) fn notes_where_it_stands(&self) -> impl IntoElement + use<> {
        let (top, scroll) = (self.top.clone(), self.scroll.clone());
        canvas(
            move |bounds, window, cx| {
                let stands = bounds.top() - scroll.bounds().top() - scroll.offset().y;
                if top.replace(Some(stands)) != Some(stands) {
                    window.defer(cx, |window, _| window.refresh());
                }
            },
            |_, (), _, _| {},
        )
        .absolute()
        .inset_0()
    }
}

pub(super) struct Index {
    search: Entity<InputState>,
    walk: Walk<&'static str>,
    places: Vec<Place>,
    scroll: ScrollHandle,
    shown: Vec<Chapter>,
    opened: Option<Chapter>,
    opened_at: Option<Pixels>,
    rooms: Rooms,
    _subscriptions: [Subscription; 1],
}

impl Index {
    pub(super) fn new(scroll: &ScrollHandle, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let search = tongue::field(say::settings::search, window, cx);
        let heard = cx.subscribe_in(&search, window, Self::hears);
        Self {
            search,
            walk: Walk::new(cx),
            places: Chapter::ALL
                .map(|chapter| Place::of(chapter, scroll, cx))
                .into(),
            scroll: scroll.clone(),
            shown: Vec::new(),
            opened: None,
            opened_at: None,
            rooms: Rooms::default(),
            _subscriptions: [heard],
        }
    }

    fn hears(
        &mut self,
        _: &Entity<InputState>,
        event: &InputEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match event {
            InputEvent::Change => {
                self.opened = None;
                self.scroll.set_offset(point(Pixels::ZERO, Pixels::ZERO));
                cx.notify();
            }
            InputEvent::PressEnter { .. } => {
                if let Some(first) = self.shown.first().copied() {
                    self.opens(first, true, window, cx);
                }
            }
            InputEvent::Focus | InputEvent::Blur => {}
        }
    }

    pub(super) fn sought(&self, cx: &App) -> Sought {
        Sought::of(&self.search.read(cx).value())
    }

    pub(super) fn place(&self, chapter: Chapter) -> Option<&Place> {
        self.places.iter().find(|place| place.chapter == chapter)
    }

    pub(super) fn shows(&mut self, shown: Vec<Chapter>) {
        self.shown = shown;
    }

    pub(super) fn seeks_nothing(&self, window: &mut Window, cx: &mut App) {
        if !self.search.read(cx).value().is_empty() {
            self.search
                .update(cx, |search, cx| search.set_value("", window, cx));
        }
    }

    pub(super) fn takes_the_keyboard(&self, window: &mut Window, cx: &mut App) {
        let field = self.search.read(cx).focus_handle(cx);
        window.focus(&field, cx);
    }

    fn opens(
        &mut self,
        chapter: Chapter,
        by_keys: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(place) = self.place(chapter) else {
            return;
        };
        if by_keys {
            window.focus(&place.focus, cx);
        }
        place.anchor.scroll_to(window, cx);
        self.leads_to(chapter);
        window.refresh();
        cx.notify();
    }

    pub(super) fn leads_to(&mut self, chapter: Chapter) {
        self.opened = Some(chapter);
        self.opened_at = None;
        self.walk.stand(chapter.way());
    }

    fn stands_at(&self, chapter: Chapter) -> Option<Pixels> {
        self.place(chapter)?.top.get()
    }

    fn here(&mut self) -> Option<Chapter> {
        let most = self.scroll.max_offset().y;
        let at = -self.scroll.offset().y;
        let has_not_moved = self.opened_at == Some(at);
        let is_still_there = |chapter: &Chapter| {
            let stands = self.stands_at(*chapter);
            has_not_moved
                || stands.is_none_or(|stands| (stands.min(most) - at).abs() <= isle::SAME_PLACE)
        };
        if let Some(opened) = self.opened.filter(is_still_there) {
            self.opened_at = Some(at);
            return Some(opened);
        }
        let above = |chapter: &&Chapter| {
            let stands = self.stands_at(**chapter);
            stands.is_some_and(|stands| stands <= at + isle::HERE)
        };
        let last = self.shown.iter().rfind(above).copied();
        last.or_else(|| self.shown.first().copied())
    }

    fn keys(&mut self, event: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        let key = event.keystroke.key.as_str();
        if event.keystroke.modifiers.modified() {
            return;
        }
        let is_writing = self.search.read(cx).focus_handle(cx).is_focused(window);
        let is_done = match key {
            "escape" if is_writing && !self.search.read(cx).value().is_empty() => {
                self.seeks_nothing(window, cx);
                true
            }
            "down" if is_writing && !self.shown.is_empty() => {
                self.walk.go(self.shown[0].way());
                self.walk.focus().clone().focus(window, cx);
                true
            }
            "up" if self.walk.is_focused(window)
                && self
                    .shown
                    .first()
                    .is_some_and(|it| self.walk.is_here(it.way())) =>
            {
                self.takes_the_keyboard(window, cx);
                true
            }
            _ => self.walk.is_focused(window) && self.walk.step(key),
        };
        if is_done {
            let shown = self.shown.iter();
            if let Some(at) = shown
                .map(|it| it.way())
                .position(|way| self.walk.is_here(way))
            {
                self.rooms.list.scroll_to_item(at);
            }
            cx.stop_propagation();
            cx.notify();
        }
    }
}

fn row(
    index: &Entity<Index>,
    chapter: Chapter,
    is_here: bool,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let ink = match is_here {
        true => cx.theme().foreground,
        false => cx.theme().muted_foreground,
    };
    let bright = cx.theme().foreground;
    let target = index.clone();
    let row = chrome_row(chapter.way(), is_here, |_, _| (), window, cx)
        .flex_none()
        .w_full()
        .role(Role::Button)
        .aria_label(chapter.title())
        .aria_selected(is_here)
        .keyboard_ring(cx)
        .kept_by_keyboard()
        .type_body()
        .text_color(ink)
        .hover(move |row| row.text_color(bright))
        .on_click(move |event, window, cx| {
            let by_keys = event.is_keyboard();
            target.update(cx, |index, cx| index.opens(chapter, by_keys, window, cx));
        })
        .child(div().flex_1().min_w_0().truncate().child(chapter.title()))
        .test_support();
    index
        .read(cx)
        .walk
        .stop(chapter.way(), row)
        .into_any_element()
}

pub(super) fn drawn(index: &Entity<Index>, window: &mut Window, cx: &mut App) -> AnyElement {
    let (here, shown) = index.update(cx, |index, cx| {
        let held = index.walk.holds(window, cx);
        let here = index.here();
        let order = index.shown.iter().map(|chapter| chapter.way()).collect();
        index.walk.lay(order, here.map(Chapter::way), held);
        (here, index.shown.clone())
    });
    let rows: Vec<_> = shown
        .into_iter()
        .map(|chapter| row(index, chapter, here == Some(chapter), window, cx))
        .collect();
    let search = blank(ids::SETTINGS_SEARCH, &index.read(cx).search)
        .named(say::settings::search())
        .sought();
    let title = div()
        .id(ids::PAGE_TITLE)
        .type_title()
        .font_medium()
        .role(Role::Heading)
        .aria_label(say::settings::settings())
        .child(say::settings::settings())
        .test_support();
    let rooms = index.read(cx).rooms.clone();
    let head = v_flex()
        .relative()
        .w_full()
        .px(space::S3)
        .pt(space::S2)
        .pb(space::S3)
        .gap(space::S2)
        .child(title)
        .child(search)
        .child(measured(&rooms.head));
    let count = rows.len();
    let list = v_flex()
        .id((ElementId::from(ids::SETTINGS_INDEX), "within"))
        .w_full()
        .gap(isle::BETWEEN)
        .children(rows);
    let within = v_flex()
        .relative()
        .w_full()
        .p(isle::PAD)
        .child(head)
        .child(rooms.listed(count, list, cx));
    let keys = index.clone();
    let island = sheet(cx)
        .flex_none()
        .w(isle::INDEX)
        .id(ids::SETTINGS_INDEX)
        .on_key_down(move |event, window, cx| {
            keys.update(cx, |index, cx| index.keys(event, window, cx));
        })
        .child(within)
        .test_support();
    div()
        .relative()
        .flex_none()
        .h_full()
        .child(measured(&rooms.outer))
        .child(island)
        .into_any_element()
}
