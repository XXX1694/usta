use std::sync::Arc;

use ade_core::{EventId, TaskSession, TimelineItem, TraceEvent};
use gpui_kit::component::v_flex;
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, Context, Div, TestSupportExt, Window, div};

use super::SessionView;
use super::cards;
use super::composer::{self, Stands};
use super::sheet::Sheet;
use crate::cockpit::Half;
use crate::field::{self, Zone};
use crate::ids;
use crate::look::Material;
use crate::surface::{self, Seam};
use crate::tokens::{island, radius, space};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Lies {
    OnTheWindow,
    InAnIsland,
}

#[derive(Default)]
pub(super) struct Beside {
    zones: Vec<Zone>,
    live: bool,
    asked: Option<EventId>,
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

    pub(super) fn on_its_sheet(&self, lies: Lies, chat: Div, cx: &App) -> Div {
        match lies {
            Lies::InAnIsland => chat.flex_1().min_h_0(),
            Lies::OnTheWindow => {
                let chat = chat.size_full();
                let sheet = surface::rimmed_at(Material::Pane, self.seam(cx), chat, cx);
                let sheet = sheet.id(ids::ISLAND_CHAT).test_support();
                div()
                    .relative()
                    .flex_1()
                    .min_h_0()
                    .child(div().absolute().inset_0().child(sheet))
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

    fn question(
        &mut self,
        Asked(asked): &Asked,
        sheet: Sheet,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        self.hold(&TimelineItem::Question(Arc::clone(asked)), window, cx);
        self.wake_until_ready(asked.id, window, cx);
        let card = cards::question(self, asked, sheet, cards::Stands::Below, cx);
        self.opened(asked.id, card, window, cx)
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
        let stands = match question {
            Some(_) => Stands::Under,
            None => Stands::Alone,
        };
        let (field, lit) = composer::composer(self, session, stands, window, cx);
        let side_sheet = self.side_sheet(session, sheet, window, cx);
        let beneath = match question {
            Some(_) => surface::beneath_what_waits(ids::WAITING_CARD, radius::PANE, true, cx),
            None => surface::beneath_a_field(ids::ISLAND_FIELD, lit, cx),
        };
        let gap = island::gap(window.viewport_size().width);
        let island = v_flex()
            .id(ids::ISLAND_COMPOSER)
            .relative()
            .w_full()
            .pb(space::S2)
            .gap(space::S1)
            .child(beneath.test_support())
            .children(question)
            .child(sheet.row(None, field))
            .children(side_sheet)
            .test_support();
        v_flex()
            .relative()
            .w_full()
            .flex_none()
            .pt(gap)
            .child(self.measured_island())
            .child(island)
    }
}
