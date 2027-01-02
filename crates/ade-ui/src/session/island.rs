use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::sync::Arc;

use ade_core::{EventId, TaskSession, TimelineItem, TraceEvent};
use gpui_kit::component::scroll::ScrollableElement as _;
use gpui_kit::component::v_flex;
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, App, Bounds, Context, Div, MouseButton, MouseDownEvent, Pixels, ScrollHandle,
    TestSupportExt, Window, div, relative,
};

use super::SessionView;
use super::cards;
use super::composer::{self, Stands};
use super::sheet::Sheet;
use crate::cockpit::Half;
use crate::field::{self, Zone};
use crate::ids;
use crate::look::Material;
use crate::motion::Edge;
use crate::surface::{self, Seam, Stretch};
use crate::tokens::{island, radius, space};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Lies {
    OnTheWindow,
    InAnIsland,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Part {
    Answer(usize),
    Acts,
}

pub(super) type Drawn = Vec<(Part, Bounds<Pixels>)>;

#[derive(Default)]
pub(super) struct Sight {
    pub(super) wanted: Rc<Cell<Option<Part>>>,
    pub(super) still_grows: Rc<Cell<bool>>,
    pub(super) drawn: Rc<RefCell<Drawn>>,
    pub(super) cut: Rc<Cell<Option<Part>>>,
    held: Option<Part>,
}

#[derive(Default)]
pub(super) struct Beside {
    zones: Vec<Zone>,
    live: bool,
    stretch: Stretch,
    asked: Option<EventId>,
    rolls: ScrollHandle,
    sight: Sight,
}

pub(super) struct Asked(Arc<TraceEvent>);

impl SessionView {
    pub(crate) fn lies_beside(&mut self, zones: Vec<Zone>, live: bool, cx: &mut Context<Self>) {
        if self.beside.zones != zones || self.beside.live != live {
            self.beside.zones = zones;
            self.beside.live = live;
            cx.notify();
        }
    }

    pub(crate) fn stretches(&mut self, stretch: Stretch, cx: &mut Context<Self>) {
        if self.beside.stretch != stretch {
            self.beside.stretch = stretch;
            cx.notify();
        }
    }

    pub(crate) fn is_about_to_be(&mut self, wide: Pixels) {
        self.room.set(wide);
    }

    pub(super) fn lies(&self, cx: &App) -> Lies {
        match self.cockpit.read(cx).shows_the_chat_aside() {
            true => Lies::InAnIsland,
            false => Lies::OnTheWindow,
        }
    }

    pub(super) fn field_beside(&self, window: &mut Window, cx: &mut App) -> Option<AnyElement> {
        let Beside { zones, live, .. } = &self.beside;
        let foot = self.foot_of_the_chat();
        (!zones.is_empty()).then(|| field::field(zones.clone(), foot, *live, window, cx))
    }

    pub(super) fn seam(&self, cx: &App) -> Option<Seam> {
        self.half(cx).map(|half| match half {
            Half::Left => Seam::Right,
            Half::Right => Seam::Left,
        })
    }

    pub(super) fn on_its_sheet(&self, lies: Lies, inside: Div, cx: &App) -> Div {
        match lies {
            Lies::InAnIsland => inside.flex_1().min_h_0(),
            Lies::OnTheWindow => {
                let stretch = self.beside.stretch;
                let chat = stretch.within(div().absolute().top_0().bottom_0());
                let chat = chat.child(inside.size_full());
                let sheet = surface::rimmed_at(Material::Pane, self.seam(cx), chat, cx);
                let sheet = sheet.id(ids::ISLAND_CHAT).test_support();
                div().relative().flex_1().min_h_0().child(
                    stretch
                        .beyond(div().absolute().top_0().bottom_0())
                        .child(sheet),
                )
            }
        }
    }

    pub fn stands_below(&self, card: EventId) -> bool {
        self.beside.asked == Some(card)
    }

    fn asked_below(&self, lies: Lies, cx: &App) -> Option<Arc<TraceEvent>> {
        if lies == Lies::InAnIsland || self.is_behind() {
            return None;
        }
        let state = self.cockpit.read(cx).state();
        match state.timeline(self.shown?)?.awaiting_user()? {
            TimelineItem::Question(asked) if !asked.waits_in_terminal() => Some(Arc::clone(asked)),
            _ => None,
        }
    }

    pub(super) fn looks_for_what_is_asked(&mut self, lies: Lies, cx: &App) -> Option<Asked> {
        let asked = self.asked_below(lies, cx);
        self.beside.asked = asked.as_ref().map(|asked| asked.id);
        asked.map(Asked)
    }

    pub(super) fn leans_into_the_box(
        &mut self,
        _: &MouseDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.leans_in = true;
        cx.notify();
        self.composer
            .update(cx, |composer, cx| composer.focus(window, cx));
    }

    pub(super) fn asked_below_now(&self) -> Option<EventId> {
        self.beside.asked
    }

    pub(super) fn sight_below(&self) -> (&Sight, &ScrollHandle) {
        (&self.beside.sight, &self.beside.rolls)
    }

    pub(super) fn bring_into_sight(&self, part: Part) {
        self.beside.sight.wanted.set(Some(part));
    }

    fn follows_the_keyboard(&mut self, card: EventId, window: &Window, cx: &App) {
        let held = self.part_with_the_keyboard(card, window, cx);
        let moved = std::mem::replace(&mut self.beside.sight.held, held) != held;
        if let Some(held) = held.filter(|_| moved) {
            self.bring_into_sight(held);
        }
        let grows = Edge::shown(true, self.fresh_since(card, cx), window, cx) != Edge::WHOLE;
        self.beside.sight.still_grows.set(grows);
    }

    fn question(
        &mut self,
        Asked(asked): &Asked,
        sheet: Sheet,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        self.hold(&TimelineItem::Question(Arc::clone(asked)), window, cx);
        self.wake_until_ready(asked.id, window, cx);
        self.follows_the_keyboard(asked.id, window, cx);
        let card = cards::question(self, asked, sheet, cards::Stands::Below, cx);
        let card = self.opened(asked.id, card, window, cx);
        let rolls = &self.beside.rolls;
        let asked_here = div()
            .id(ids::ISLAND_ASKED)
            .w_full()
            .flex_shrink_1()
            .min_h_0()
            .overflow_y_scroll()
            .track_scroll(rolls)
            .child(card)
            .child(self.seen_tall(asked.id, rolls))
            .test_support();
        v_flex()
            .relative()
            .w_full()
            .flex_shrink_1()
            .min_h_0()
            .child(asked_here)
            .child(self.ends_on_a_whole_part(cx))
            .vertical_scrollbar(rolls)
            .into_any_element()
    }

    pub(super) fn island_of_the_field(
        &mut self,
        session: &TaskSession,
        asked: Option<&Asked>,
        sheet: Sheet,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let question = asked.map(|asked| self.question(asked, sheet, window, cx));
        let is_asked = question.is_some();
        let stands = match is_asked {
            true => Stands::Under,
            false => Stands::Alone,
        };
        let (field, lit) = composer::composer(self, session, stands, window, cx);
        let gap = island::gap(window.viewport_size().width);
        let above = self.foot_of_the_chat() + gap;
        let side_sheet = self.side_sheet(session, (sheet, above), window, cx);
        let beneath = match is_asked {
            true => surface::beneath_what_waits(ids::WAITING_CARD, radius::PANE, true, cx),
            false => surface::beneath_a_field(ids::ISLAND_FIELD, lit, cx),
        };
        let beneath = self.beside.stretch.beyond(beneath);
        let ends_here = side_sheet.is_none();
        let field = sheet
            .row(None, field)
            .flex_none()
            .when(ends_here, |field| field.pb(space::S2))
            .on_mouse_down(MouseButton::Left, cx.listener(Self::leans_into_the_box));
        let island = v_flex()
            .id(ids::ISLAND_COMPOSER)
            .relative()
            .w_full()
            .when(!ends_here, |island| island.pb(space::S2))
            .gap(space::S1)
            .when(is_asked, |island| island.flex_shrink_1().min_h_0())
            .child(beneath.test_support())
            .children(question)
            .child(field)
            .children(side_sheet)
            .test_support();
        v_flex()
            .relative()
            .w_full()
            .flex_none()
            .pt(gap)
            .when(is_asked, |island| {
                island.max_h(relative(island::most_of_what_is_asked()))
            })
            .child(self.measured_island())
            .child(island)
    }
}
