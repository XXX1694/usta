use std::panic::Location;

use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, App, Bounds, DispatchPhase, Element, ElementId, GlobalElementId, Hitbox,
    HitboxBehavior, InspectorElementId, LayoutId, List, ListOffset, ListState, Pixels, ScrollEvent,
    Window, list, px,
};

use super::{Stand, Steady, Stood};

const A_LINE_OF_THE_WHEEL: Pixels = px(20.);
const NEAR_ENOUGH: Pixels = px(0.5);
const MOST_TRIES: usize = 6;
const MOST_UNMEASURED: usize = 12;

type KeyAt<K> = Box<dyn Fn(usize, &App) -> Option<K>>;
type PlaceOf<K> = Box<dyn Fn(K, &App) -> Option<usize>>;

pub(crate) struct Names<K> {
    pub key_at: KeyAt<K>,
    pub place_of: PlaceOf<K>,
}

pub(crate) struct SteadyList<K> {
    rows: ListState,
    steady: Steady<K>,
    names: Names<K>,
    is_free: bool,
    drawn: List,
}

pub(crate) fn steady_list<K: Copy + 'static>(
    rows: &ListState,
    steady: &Steady<K>,
    names: Names<K>,
    row: impl FnMut(usize, &mut Window, &mut App) -> AnyElement + 'static,
) -> SteadyList<K> {
    SteadyList {
        rows: rows.clone(),
        steady: steady.clone(),
        names,
        is_free: false,
        drawn: list(rows.clone(), row).size_full(),
    }
}

#[derive(Clone, Copy, Debug)]
struct Grip {
    ix: usize,
    top: Pixels,
    bottom: Pixels,
    by_the_foot: bool,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Step {
    By(Pixels),
    To(usize, Pixels),
}

impl<K: Copy + 'static> SteadyList<K> {
    pub(crate) fn free(mut self, is_free: bool) -> Self {
        self.is_free = is_free;
        self
    }

    fn grips(&self, width: Pixels, cx: &App) -> Vec<Grip> {
        let mut stand = self.steady.stand.borrow_mut();
        let is_ours = stand.left_at == Some(self.rows.logical_scroll_top());
        stand.is_by_hand &= is_ours;
        let is_free = self.is_free || self.rows.is_following_tail() || stand.width != width;
        if is_free || !is_ours || !stand.holds() {
            return Vec::new();
        }
        let is_shifted = stand.is_shifted;
        let due = stand.due().into_iter();
        due.filter_map(|row| {
            Some(Grip {
                ix: (self.names.place_of)(row.key, cx)?,
                top: row.top,
                bottom: row.bottom,
                by_the_foot: is_shifted && row.top < Pixels::ZERO,
            })
        })
        .collect()
    }

    fn is_at_an_end(&self, by: Pixels, view: Bounds<Pixels>) -> bool {
        if by < Pixels::ZERO {
            let top = self.rows.logical_scroll_top();
            return top.item_ix == 0 && top.offset_in_item <= NEAR_ENOUGH;
        }
        let last = self.rows.item_count().checked_sub(1);
        let last = last.and_then(|last| self.rows.bounds_for_item(last));
        last.is_some_and(|last| last.bottom() <= view.bottom() + NEAR_ENOUGH)
    }

    fn step_to(&self, grips: &[Grip], view: Bounds<Pixels>) -> Option<Step> {
        let first = grips.first()?;
        let off = grips.iter().find_map(|grip| {
            let row = self.rows.bounds_for_item(grip.ix)?;
            Some(match grip.by_the_foot {
                true => row.bottom() - view.top() - grip.bottom,
                false => row.top() - view.top() - grip.top,
            })
        });
        match off {
            Some(by) if by.abs() <= NEAR_ENOUGH || self.is_at_an_end(by, view) => None,
            Some(by) => Some(Step::By(by)),
            None => Some(Step::To(first.ix, first.top)),
        }
    }

    fn takes(&self, step: Step) {
        self.rows.pause_following_tail();
        match step {
            Step::By(by) => self.rows.scroll_by(by),
            Step::To(item_ix, top) => {
                self.rows.scroll_to(ListOffset {
                    item_ix,
                    offset_in_item: Pixels::ZERO,
                });
                self.rows.scroll_by(-top);
            }
        }
    }

    fn remembers(&self, view: Bounds<Pixels>, cx: &App) {
        let top = self.rows.logical_scroll_top();
        let mut stood = Vec::new();
        let mut unmeasured = 0;
        for ix in top.item_ix..self.rows.item_count() {
            let Some(row) = self.rows.bounds_for_item(ix) else {
                unmeasured += 1;
                if unmeasured > MOST_UNMEASURED {
                    break;
                }
                continue;
            };
            if row.top() >= view.bottom() {
                break;
            }
            stood.extend((self.names.key_at)(ix, cx).map(|key| Stood {
                key,
                top: row.top() - view.top(),
                bottom: row.bottom() - view.top(),
            }));
        }
        let mut stand = self.steady.stand.borrow_mut();
        *stand = Stand {
            rows: stood,
            left_at: Some(top),
            width: view.size.width,
            wheeled: Pixels::ZERO,
            is_by_hand: stand.is_by_hand,
            is_shifted: false,
            has_unready: unmeasured > 0,
        };
    }
}

impl<K: Copy + 'static> IntoElement for SteadyList<K> {
    type Element = Self;

    fn into_element(self) -> Self {
        self
    }
}

impl<K: Copy + 'static> Element for SteadyList<K> {
    type RequestLayoutState = <List as Element>::RequestLayoutState;
    type PrepaintState = (Hitbox, <List as Element>::PrepaintState);

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, Self::RequestLayoutState) {
        self.drawn.request_layout(None, None, window, cx)
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        layout: &mut Self::RequestLayoutState,
        window: &mut Window,
        cx: &mut App,
    ) -> Self::PrepaintState {
        let hitbox = window.insert_hitbox(bounds, HitboxBehavior::Normal);
        let grips = self.grips(bounds.size.width, cx);
        let mut tries = 0;
        let laid = loop {
            self.steady.unready.borrow_mut().clear();
            let laid = window.transact(|window| {
                let laid = self.drawn.prepaint(None, None, bounds, layout, window, cx);
                let step = self.step_to(&grips, bounds);
                match step.filter(|_| tries < MOST_TRIES) {
                    Some(step) => Err(step),
                    None => Ok(laid),
                }
            });
            match laid {
                Ok(laid) => break laid,
                Err(step) => self.takes(step),
            }
            tries += 1;
        };
        self.remembers(bounds, cx);
        (hitbox, laid)
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        layout: &mut Self::RequestLayoutState,
        (hitbox, laid): &mut Self::PrepaintState,
        window: &mut Window,
        cx: &mut App,
    ) {
        let (rows, steady, over) = (self.rows.clone(), self.steady.clone(), hitbox.id);
        window.on_mouse_event(move |event: &ScrollEvent, phase, window, _| {
            if phase == DispatchPhase::Bubble && over.should_handle_scroll(window) {
                let by = event.delta.pixel_delta(A_LINE_OF_THE_WHEEL).y;
                steady.turned(&rows, by);
            }
        });
        self.drawn
            .paint(None, None, bounds, layout, laid, window, cx);
    }
}
