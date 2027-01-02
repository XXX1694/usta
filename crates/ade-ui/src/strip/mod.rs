mod doors;
mod lay;
mod more;
mod moves;
mod pills;

use std::cell::Cell;
use std::collections::HashMap;
use std::rc::Rc;

use ade_core::SessionId;
use gpui_kit::component::h_flex;
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, App, Context, Entity, FocusHandle, Pixels, Subscription, TestSupportExt, Window,
    canvas, div,
};

use crate::cockpit::Cockpit;
use crate::column_head::{self, Rule};
use crate::focus::Walk;
use crate::kept::still;
use crate::motion::Plate;
use crate::names::Names;
use crate::panel::Trees;
use crate::sidebar::Rooms;
use crate::signal::Running;
use crate::tokens::{island, size};
use crate::{ids, release};

use pills::Pill;

pub struct Strip {
    cockpit: Entity<Cockpit>,
    trees: Trees,
    names: Names,
    rooms: Rooms<Pill>,
    plate: Plate<SessionId>,
    walk: Walk<SessionId>,
    stops: [FocusHandle; 8],
    room: Rc<Cell<Option<Pixels>>>,
    running: HashMap<SessionId, Entity<Running>>,
    _subscriptions: [Subscription; 2],
}

#[derive(Clone, Copy)]
enum Door {
    Home,
    Projects,
    Begin,
    Waiting,
    Limits,
    Search,
    Panel,
    Newer,
}

pub(crate) fn placed(strip: &Entity<Strip>, window: &Window) -> AnyElement {
    let strip = still(strip.clone(), size::HEAD, true, window);
    div().flex_none().w_full().child(strip).into_any_element()
}

impl Strip {
    pub fn new(cockpit: Entity<Cockpit>, trees: Trees, cx: &mut Context<Self>) -> Self {
        let updating = release::update(cx);
        let subscriptions = [
            cx.observe(&cockpit, |_, _, cx| cx.notify()),
            cx.observe(&updating, |_, _, cx| cx.notify()),
        ];
        Self {
            cockpit,
            trees,
            names: Names::default(),
            rooms: Rooms::default(),
            plate: Plate::default(),
            walk: Walk::new(cx),
            stops: [(); 8].map(|()| cx.focus_handle().tab_stop(true)),
            room: Rc::default(),
            running: HashMap::new(),
            _subscriptions: subscriptions,
        }
    }

    pub(super) fn running_sign(
        &mut self,
        session: SessionId,
        place: &'static str,
        cx: &mut App,
    ) -> Entity<Running> {
        self.running
            .entry(session)
            .or_insert_with(|| Running::hold(session, place, cx))
            .clone()
    }

    pub fn running_of(&self, session: SessionId) -> Option<Entity<Running>> {
        self.running.get(&session).cloned()
    }

    fn stop(&self, door: Door) -> &FocusHandle {
        &self.stops[door as usize]
    }

    fn room_watch(&self, cx: &Context<Self>) -> impl IntoElement + use<> {
        let (room, view) = (Rc::clone(&self.room), cx.entity());
        canvas(
            move |bounds, window, cx| {
                let found = Some(bounds.size.width);
                if room.replace(found) != found {
                    window.defer(cx, move |_, cx| view.update(cx, |_, cx| cx.notify()));
                }
            },
            |_, (), _, _| {},
        )
        .absolute()
        .size_full()
    }
}

impl Render for Strip {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let view = self.cockpit.read(cx);
        let (width, is_alone) = (view.fit_widths().window, view.stands_alone());
        let row = h_flex()
            .pl(column_head::lights_room(window))
            .pr(island::EDGE)
            .gap(island::gap(width));
        let row = match is_alone {
            true => row,
            false => {
                let pills = self.pills(window, cx);
                let room = h_flex()
                    .id(ids::STRIP_ROOM)
                    .relative()
                    .flex_1()
                    .min_w_0()
                    .h_full()
                    .overflow_hidden()
                    .child(self.room_watch(cx))
                    .child(pills)
                    .test_support();
                row.child(self.places(window, cx))
                    .child(room)
                    .children(self.waiting(window, cx))
                    .children(self.limits(window, cx))
                    .child(self.tools(window, cx))
            }
        };
        column_head::strip_head(ids::WINDOW_STRIP, Rule::Open, row, cx)
    }
}
