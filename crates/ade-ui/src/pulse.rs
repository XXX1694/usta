use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::panic::Location;
use std::rc::Rc;
use std::time::{Duration, Instant};

use gpui_kit::{
    AnyElement, App, Bounds, Element, ElementId, EntityId, Global, GlobalElementId,
    InspectorElementId, LayoutId, Pixels, Task, Window, WindowId,
};

use crate::motion::now;
use crate::tokens::motion::STEP;

struct Beat {
    due: Instant,
    moving: HashSet<EntityId>,
    along: HashSet<EntityId>,
    _wake: Task<()>,
}

impl Beat {
    fn at(due: Instant, along: HashSet<EntityId>, window: &Window, cx: &App) -> Self {
        Self {
            due,
            moving: HashSet::new(),
            along,
            _wake: wake(due, window, cx),
        }
    }
}

#[derive(Clone)]
struct Pulse {
    epoch: Instant,
    beats: Rc<RefCell<HashMap<WindowId, Beat>>>,
}

impl Global for Pulse {}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Part {
    Moves,
    GoesAlong,
}

fn steps(elapsed: Duration) -> u32 {
    let steps = elapsed.as_nanos() / STEP.as_nanos();
    u32::try_from(steps).unwrap_or(u32::MAX)
}

fn share(elapsed: Duration, period: Duration) -> f32 {
    let whole = (period.as_nanos() / STEP.as_nanos()).max(1);
    let at = (elapsed.as_nanos() / STEP.as_nanos()) % whole;
    at as f32 / whole as f32
}

fn wake(due: Instant, window: &Window, cx: &App) -> Task<()> {
    window.spawn(cx, async move |cx| {
        loop {
            let left = due.saturating_duration_since(cx.background_executor().now());
            if left.is_zero() {
                break;
            }
            cx.background_executor().timer(left).await;
        }
        cx.update(strike).ok();
    })
}

fn strike(window: &mut Window, cx: &mut App) {
    let id = window.window_handle().window_id();
    let beats = Rc::clone(&cx.global::<Pulse>().beats);
    let Some(beat) = beats.borrow_mut().remove(&id) else {
        return;
    };
    if beat.moving.is_empty() {
        beat.along.into_iter().for_each(|view| cx.notify(view));
        return;
    }
    if !beat.along.is_empty() {
        let next = Beat::at(beat.due + STEP, beat.along, window, cx);
        beats.borrow_mut().insert(id, next);
    }
    beat.moving.into_iter().for_each(|view| cx.notify(view));
}

fn follow(part: Part, window: &Window, cx: &mut App) -> Duration {
    let at = now(cx);
    if !cx.has_global::<Pulse>() {
        cx.set_global(Pulse {
            epoch: at,
            beats: Rc::default(),
        });
    }
    let pulse = cx.global::<Pulse>().clone();
    let elapsed = at.saturating_duration_since(pulse.epoch);
    let mut beats = pulse.beats.borrow_mut();
    let id = window.window_handle().window_id();
    if beats.get(&id).is_none_or(|beat| beat.due <= at) {
        let due = pulse.epoch + STEP * (steps(elapsed) + 1);
        beats.insert(id, Beat::at(due, HashSet::new(), window, cx));
    }
    if let Some(beat) = beats.get_mut(&id) {
        let views = match part {
            Part::Moves => &mut beat.moving,
            Part::GoesAlong => &mut beat.along,
        };
        views.insert(window.current_view());
    }
    elapsed
}

pub fn go_along(window: &Window, cx: &mut App) {
    follow(Part::GoesAlong, window, cx);
}

type Draw = Box<dyn FnOnce(f32) -> AnyElement>;

pub struct InTime {
    period: Duration,
    draw: Option<Draw>,
}

pub fn in_time(period: Duration, draw: impl FnOnce(f32) -> AnyElement + 'static) -> InTime {
    InTime {
        period,
        draw: Some(Box::new(draw)),
    }
}

impl Element for InTime {
    type RequestLayoutState = Option<AnyElement>;
    type PrepaintState = ();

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
        let at = if cx.reduce_motion() {
            0.0
        } else {
            share(follow(Part::Moves, window, cx), self.period)
        };
        let mut drawn = self.draw.take().map(|draw| draw(at));
        let layout = match &mut drawn {
            Some(drawn) => drawn.request_layout(window, cx),
            None => window.request_layout(Default::default(), [], cx),
        };
        (layout, drawn)
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        drawn: &mut Self::RequestLayoutState,
        window: &mut Window,
        cx: &mut App,
    ) {
        if let Some(drawn) = drawn {
            drawn.prepaint(window, cx);
        }
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        drawn: &mut Self::RequestLayoutState,
        (): &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        if let Some(drawn) = drawn {
            drawn.paint(window, cx);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_period_is_walked_in_whole_steps() {
        let period = STEP * 60;
        assert_eq!(share(Duration::ZERO, period), 0.0);
        assert_eq!(share(STEP - Duration::from_nanos(1), period), 0.0);
        assert_eq!(share(STEP * 15, period), 0.25);
        assert_eq!(share(STEP * 60, period), 0.0);
        assert_eq!(share(STEP * 75, period), 0.25);
    }
}
