use std::time::Instant;

use gpui_kit::{App, ElementId, Entity, Hsla, WeakEntity, Window};

use super::{child, now};
use crate::tokens::ease_out;
use crate::tokens::motion::FAST;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Hover {
    on: bool,
    since: Option<Instant>,
    from: f32,
}

impl Hover {
    fn rests(self) -> f32 {
        f32::from(u8::from(self.on))
    }

    fn passed(self, now: Instant) -> Option<f32> {
        let elapsed = now.saturating_duration_since(self.since?);
        (elapsed < FAST).then(|| elapsed.as_secs_f32() / FAST.as_secs_f32())
    }

    fn shown(self, now: Instant) -> f32 {
        match self.passed(now) {
            Some(passed) => self.from + (self.rests() - self.from) * ease_out(passed),
            None => self.rests(),
        }
    }

    fn turned(self, on: bool, now: Instant, still: bool) -> Self {
        match still {
            true => Self {
                on,
                since: None,
                from: 0.0,
            },
            false => Self {
                on,
                since: Some(now),
                from: self.shown(now),
            },
        }
    }
}

pub(crate) fn hovering(
    id: &ElementId,
    window: &mut Window,
    cx: &mut App,
) -> (f32, impl Fn(&bool, &mut Window, &mut App) + 'static) {
    let state = window.use_keyed_state(child(id, "hovered"), cx, |_, _| Hover::default());
    let (hover, at) = (*state.read(cx), now(cx));
    let moves = hover.passed(at).is_some() && !cx.reduce_motion();
    let share = match moves {
        true => hover.shown(at),
        false => hover.rests(),
    };
    if moves {
        window.request_animation_frame();
    }
    let track = move |now_on: &bool, _: &mut Window, cx: &mut App| {
        let (at, still) = (now(cx), cx.reduce_motion());
        state.update(cx, |hover, cx| {
            if hover.on != *now_on {
                *hover = hover.turned(*now_on, at, still);
                cx.notify();
            }
        });
    };
    (share, track)
}

#[derive(Clone)]
pub struct Press(Entity<bool>);

#[derive(Clone)]
pub struct WeakPress(WeakEntity<bool>);

impl Press {
    pub fn is_down(&self, cx: &App) -> bool {
        *self.0.read(cx)
    }

    pub fn set(&self, down: bool, cx: &mut App) {
        self.0.update(cx, |is_down, cx| {
            if *is_down != down {
                *is_down = down;
                cx.notify();
            }
        });
    }

    pub fn weak(&self) -> WeakPress {
        WeakPress(self.0.downgrade())
    }
}

impl WeakPress {
    pub fn is_shown(&self) -> bool {
        self.0.upgrade().is_some()
    }

    pub fn goes_down(&self, cx: &mut App) {
        if let Some(press) = self.0.upgrade() {
            Press(press).set(true, cx);
        }
    }
}

pub fn pressing(id: &ElementId, window: &mut Window, cx: &mut App) -> Press {
    Press(window.use_keyed_state(child(id, "pressed"), cx, |_, _| false))
}

pub fn hover_fill(
    id: &ElementId,
    fill: Hsla,
    window: &mut Window,
    cx: &mut App,
) -> (Hsla, impl Fn(&bool, &mut Window, &mut App) + 'static) {
    let (share, track) = hovering(id, window, cx);
    (fill.opacity(share), track)
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::*;

    const fn millis(millis: u64) -> Duration {
        Duration::from_millis(millis)
    }

    #[test]
    fn a_fill_comes_quickly_and_goes_the_same_way() {
        let start = Instant::now();
        let over = Hover::default().turned(true, start, false);
        assert_eq!(over.shown(start), 0.0);
        assert!(
            over.shown(start + millis(16)) > 0.3,
            "seen in its first frame"
        );
        assert!(over.shown(start + millis(50)) > 0.75);
        assert_eq!(over.shown(start + FAST), 1.0);
        let away = over.turned(false, start + FAST, false);
        assert_eq!(away.shown(start + FAST), 1.0);
        assert_eq!(away.shown(start + FAST * 2), 0.0);
    }

    #[test]
    fn a_pointer_that_turns_back_half_way_goes_on_from_where_the_fill_is() {
        let start = Instant::now();
        let over = Hover::default().turned(true, start, false);
        let left_at = start + millis(30);
        let reached = over.shown(left_at);
        assert!(reached > 0.4 && reached < 0.7, "{reached}");
        let away = over.turned(false, left_at, false);
        assert_eq!(away.shown(left_at), reached, "no jump to the full fill");
        let fades: Vec<f32> = (0..=120)
            .map(|after| away.shown(left_at + millis(after)))
            .collect();
        assert!(fades.is_sorted_by(|before, after| before >= after));
        let back_at = left_at + millis(30);
        let back = away.turned(true, back_at, false);
        assert_eq!(back.shown(back_at), away.shown(back_at), "nor to nothing");
        assert_eq!(back.shown(back_at + FAST), 1.0);
    }

    #[test]
    fn with_reduced_motion_a_fill_is_there_or_not() {
        let start = Instant::now();
        let over = Hover::default().turned(true, start, true);
        assert_eq!(over.shown(start), 1.0);
        assert_eq!(over.passed(start), None, "and asks for no frame");
        let away = over.turned(false, start, true);
        assert_eq!(away.shown(start), 0.0);
    }
}
