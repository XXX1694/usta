use std::collections::HashMap;
use std::rc::Rc;
use std::sync::Arc;

use ade_core::{EventId, TimelineItem, ToolRow, TraceEvent, TracePayload};
use ade_words as say;
use gpui_kit::component::{ActiveTheme, h_flex};
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, App, Context, Entity, ListOffset, Role, SharedString, Subscription, TestSupportExt,
    Window, div, px,
};

use super::SessionView;
use super::pages::Place;
use super::sheet::Sheet as Page;
use crate::drawing::{Drawn, Grown, Opens, Plate, Sheet, open_large, room_for};
use crate::emblem::emblem;
use crate::marks::tool_icon;
use crate::tokens::{Type, inner_ring, radius, sheet, space};
use crate::widgets::ROW_GROUP;
use crate::{fill, ids};

struct Kept {
    event: Arc<TraceEvent>,
    plate: Option<Entity<Plate>>,
    _watched: Option<Subscription>,
}

#[derive(Default)]
pub(super) struct Figures {
    kept: HashMap<EventId, Kept>,
}

fn sheet_of(event: &TraceEvent) -> Option<Sheet> {
    match &event.payload {
        TracePayload::Drawing { drawing, .. } => Sheet::read(drawing),
        _ => None,
    }
}

impl SessionView {
    pub fn figures_kept(&self) -> usize {
        self.figures.kept.len()
    }

    fn drawing_room(&self) -> f32 {
        room_for(self.sheet().measure(self.room.get()))
    }

    pub(super) fn look_of(&self, text: EventId, cx: &App) -> Drawn {
        Drawn {
            room: self.drawing_room(),
            arrives: self.is_fresh(text, cx),
        }
    }

    pub(super) fn keep_figure(&mut self, item: &TimelineItem, cx: &mut Context<Self>) {
        let TimelineItem::Drawing(event) = item else {
            return;
        };
        let (id, room) = (event.id, self.drawing_room());
        let known = self.figures.kept.get(&id);
        if known.is_none_or(|known| !Arc::ptr_eq(&known.event, event)) {
            let sheet = sheet_of(event);
            let before = known.and_then(|known| known.plate.clone());
            let plate = match (sheet, before) {
                (Some(sheet), Some(plate)) => {
                    plate.update(cx, |plate, cx| plate.show(sheet, cx));
                    Some(plate)
                }
                (Some(sheet), None) => Some(self.new_plate(id, sheet, cx)),
                (None, _) => None,
            };
            let watched = plate.as_ref().map(|plate| {
                cx.subscribe(plate, move |this, _, _: &Grown, cx| {
                    if let Some(at) = this.place_of(id, cx) {
                        this.list.remeasure_items(at..at + 1);
                    }
                    cx.notify();
                })
            });
            self.figures.kept.insert(
                id,
                Kept {
                    event: Arc::clone(event),
                    plate,
                    _watched: watched,
                },
            );
        }
        let plate = self.figures.kept.get(&id).and_then(|it| it.plate.clone());
        if let Some(plate) = plate {
            plate.update(cx, |plate, cx| plate.fit(room, cx));
        }
    }

    fn new_plate(&self, id: EventId, sheet: Sheet, cx: &mut Context<Self>) -> Entity<Plate> {
        let (cockpit, session) = (self.cockpit.downgrade(), self.shown);
        let opens: Opens = Rc::new(move |path, _, cx| {
            let Some(session) = session else {
                return;
            };
            let _ = cockpit.update(cx, |cockpit, cx| {
                cockpit.open_drawn_file(session, path, cx);
            });
        });
        let arrives = self.is_fresh(id, cx);
        cx.new(|cx| Plate::new(ids::drawing(id), sheet, arrives, cx).opening(opens))
    }

    fn place_of(&self, key: EventId, cx: &App) -> Option<usize> {
        let state = self.cockpit.read(cx).state();
        let items = state.timeline(self.shown?)?.items();
        items.iter().position(|item| item.key() == key)
    }

    pub(super) fn open_the_drawing(
        &mut self,
        key: EventId,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        let state = self.cockpit.read(cx).state();
        let event = self
            .shown
            .and_then(|session| state.timeline(session))
            .and_then(|timeline| timeline.event(key))
            .cloned();
        match event.as_ref().map(|event| &event.payload) {
            Some(TracePayload::Drawing { .. }) => {
                if let Some(sheet) = event.as_deref().and_then(sheet_of) {
                    open_large(&sheet, window, cx);
                }
                true
            }
            Some(TracePayload::Redrawn { drawing }) => {
                self.lead_to(*drawing, cx);
                true
            }
            _ => false,
        }
    }

    pub(super) fn lead_to(&mut self, drawing: EventId, cx: &mut Context<Self>) {
        let place = self.place_of(drawing, cx);
        if place.is_none() {
            self.seek(Place::Drawing(drawing), cx);
        }
        if let Some(item_ix) = place {
            self.goes_elsewhere();
            self.list.scroll_to(ListOffset {
                item_ix,
                offset_in_item: px(0.),
            });
            cx.notify();
        }
    }
}

pub(super) fn figure(
    view: &SessionView,
    event: &Arc<TraceEvent>,
    window: &Window,
    cx: &Context<SessionView>,
) -> AnyElement {
    let key = event.id;
    let ring = cx.theme().ring;
    let kept = view.figures.kept.get(&key);
    let body = match kept.and_then(|kept| kept.plate.clone()) {
        Some(plate) => div().w_full().child(plate),
        None => div()
            .type_meta()
            .text_color(cx.theme().muted_foreground)
            .child(say::session::drawing_that_cannot_be()),
    };
    let body = body
        .id(ids::timeline_event(key))
        .when(view.rings(key, window), |body| {
            body.rounded(radius::MD).shadow(inner_ring(ring))
        })
        .test_support();
    div()
        .relative()
        .w_full()
        .child(view.sheet().row(None, body))
        .children(view.sighted(key))
        .into_any_element()
}

pub(super) fn changed(
    view: &SessionView,
    row: &ToolRow,
    page: Page,
    window: &Window,
    cx: &Context<SessionView>,
) -> AnyElement {
    let theme = cx.theme();
    let (quiet, bright, ring) = (theme.muted_foreground, theme.foreground, theme.ring);
    let hover = fill::hover(cx);
    let key = row.key();
    let title = row.label().text;
    let sign = emblem(
        ids::emblem(key),
        tool_icon(row.kind()),
        say::session::drawing_changed(),
        sheet::ENTRY.px(),
        quiet,
    );
    let (beside, inline) = page.placed(sign.into_any_element());
    let body = h_flex()
        .id(ids::timeline_row(key))
        .h(sheet::ENTRY)
        .mx(-space::S2)
        .px(space::S2)
        .gap(space::S2)
        .rounded(radius::MD)
        .type_meta()
        .text_color(quiet)
        .cursor_pointer()
        .role(Role::Button)
        .aria_label(format!("{}, {title}", say::session::drawing_changed()))
        .hover(move |row| row.bg(hover))
        .when(view.rings(key, window), |row| row.shadow(inner_ring(ring)))
        .on_click(cx.listener(move |this, _, window, cx| {
            this.open_the_drawing(key, window, cx);
        }))
        .children(inline)
        .child(div().flex_none().child(say::session::drawing_changed()))
        .child(
            div()
                .min_w_0()
                .truncate()
                .text_color(bright)
                .child(SharedString::from(title)),
        )
        .child(div().flex_1())
        .child(
            div()
                .flex_none()
                .text_color(fill::idle(cx))
                .group_hover(ROW_GROUP, move |show| show.text_color(bright))
                .child(say::session::show()),
        )
        .test_support();
    div()
        .relative()
        .w_full()
        .child(page.row(beside, body).group(ROW_GROUP))
        .children(view.sighted(key))
        .into_any_element()
}
