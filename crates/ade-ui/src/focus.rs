use std::cell::Cell;
use std::rc::Rc;

use gpui_kit::component::ActiveTheme;
use gpui_kit::prelude::*;
use gpui_kit::{
    App, Bounds, FocusHandle, InteractiveElement, ListState, Pixels, ScrollHandle, Window, canvas,
    point, px,
};

use crate::tokens::inner_ring;

pub trait Keyboard: InteractiveElement {
    fn keyboard_ring(self, cx: &App) -> Self {
        let ring = inner_ring(cx.theme().ring);
        self.focus_visible(move |style| style.shadow(ring))
    }

    fn kept_by_keyboard(self) -> Self {
        self.on_any_mouse_down(|_, window, _| window.prevent_default())
    }

    fn keyboard_stop(self, cx: &App) -> Self {
        self.tab_index(0).keyboard_ring(cx).kept_by_keyboard()
    }
}

impl<T: InteractiveElement> Keyboard for T {}

pub struct Walk<K> {
    focus: FocusHandle,
    at: Option<K>,
    preferred: Option<K>,
    order: Vec<K>,
    unseen: Rc<Cell<bool>>,
}

impl<K: Copy + PartialEq> Walk<K> {
    pub fn new(cx: &App) -> Self {
        Self {
            focus: cx.focus_handle().tab_stop(true),
            at: None,
            preferred: None,
            order: Vec::new(),
            unseen: Rc::default(),
        }
    }

    pub fn focus(&self) -> &FocusHandle {
        &self.focus
    }

    pub fn is_focused(&self, window: &Window) -> bool {
        self.focus.is_focused(window)
    }

    pub fn holds(&self, window: &Window, cx: &App) -> bool {
        self.focus.contains_focused(window, cx)
    }

    pub fn here(&self) -> Option<K> {
        self.at
    }

    pub fn is_here(&self, key: K) -> bool {
        self.at == Some(key)
    }

    pub fn stop<E: InteractiveElement>(&self, key: K, row: E) -> E {
        if self.is_here(key) {
            row.track_focus(&self.focus)
        } else {
            row
        }
    }

    pub fn lay(&mut self, order: Vec<K>, preferred: Option<K>, held: bool) {
        let preferred = preferred.filter(|key| order.contains(key));
        let turned = std::mem::replace(&mut self.preferred, preferred) != preferred;
        let kept = self.at.filter(|key| order.contains(key));
        let beside = || {
            let was = self.order.iter().position(|key| self.at == Some(*key))?;
            order.get(was.min(order.len().checked_sub(1)?)).copied()
        };
        self.at = if turned && !held {
            preferred.or(kept)
        } else {
            kept.or_else(beside)
        }
        .or(preferred)
        .or_else(|| order.first().copied());
        self.order = order;
    }

    pub fn stand(&mut self, key: K) {
        self.at = Some(key);
    }

    pub fn go(&mut self, key: K) {
        self.at = Some(key);
        self.unseen.set(true);
    }

    pub fn step(&mut self, key: &str) -> bool {
        let Some(next) = stepped(key, self.position(), self.order.len()) else {
            return false;
        };
        self.go(self.order[next]);
        true
    }

    pub fn before(&self, is: impl Fn(K) -> bool) -> Option<K> {
        let at = self.position()?;
        self.order[..at].iter().rev().copied().find(|key| is(*key))
    }

    fn position(&self) -> Option<usize> {
        let at = self.at?;
        self.order.iter().position(|key| *key == at)
    }

    pub fn sight<F>(&self, shift: F) -> impl IntoElement + use<K, F>
    where
        F: Fn(Bounds<Pixels>, &mut Window, &mut App) + 'static,
    {
        let unseen = self.unseen.clone();
        canvas(
            move |bounds, window, cx| {
                if unseen.replace(false) {
                    shift(bounds, window, cx);
                }
            },
            |_, (), _, _| {},
        )
        .absolute()
        .inset_0()
    }

    pub fn sight_in(&self, scroll: &ScrollHandle) -> impl IntoElement + use<K> {
        let scroll = scroll.clone();
        self.sight(move |bounds, window, cx| scrolled_to(&scroll, bounds, window, cx))
    }

    pub fn sight_in_list(
        &self,
        list: &ListState,
        above: Pixels,
        below: Pixels,
    ) -> impl IntoElement + use<K> {
        let list = list.clone();
        self.sight(move |row, window, cx| {
            let list = list.clone();
            window.defer(cx, move |window, _| {
                let mut view = list.viewport_bounds();
                view.origin.y += above;
                view.size.height -= above + below;
                let by = overshoot(row, view);
                if by != px(0.) {
                    list.scroll_by(by);
                    window.refresh();
                }
            });
        })
    }
}

pub fn scrolled_to(scroll: &ScrollHandle, row: Bounds<Pixels>, window: &mut Window, cx: &mut App) {
    let by = overshoot(row, scroll.bounds());
    if by != px(0.) {
        let at = scroll.offset();
        scroll.set_offset(point(at.x, at.y - by));
        window.defer(cx, |window, _| window.refresh());
    }
}

pub fn overshoot(row: Bounds<Pixels>, view: Bounds<Pixels>) -> Pixels {
    if row.top() < view.top() {
        row.top() - view.top()
    } else if row.bottom() > view.bottom() {
        (row.bottom() - view.bottom()).min(row.top() - view.top())
    } else {
        px(0.)
    }
}

fn stepped(key: &str, at: Option<usize>, count: usize) -> Option<usize> {
    let last = count.checked_sub(1)?;
    match (key, at) {
        ("up", Some(at)) => Some(at.saturating_sub(1)),
        ("down", Some(at)) => Some((at + 1).min(last)),
        ("home", _) | ("down", None) => Some(0),
        ("end", _) | ("up", None) => Some(last),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use gpui_kit::{Bounds, TestAppContext, point, px, size};

    use super::{Walk, overshoot, stepped};

    #[test]
    fn arrows_stop_at_the_ends_of_a_list() {
        assert_eq!(stepped("up", Some(0), 3), Some(0));
        assert_eq!(stepped("down", Some(2), 3), Some(2));
        assert_eq!(stepped("home", Some(2), 3), Some(0));
        assert_eq!(stepped("end", None, 3), Some(2));
        assert_eq!(stepped("tab", Some(1), 3), None);
        assert_eq!(stepped("down", None, 0), None);
    }

    #[test]
    fn a_row_is_brought_into_view_by_the_shortest_way() {
        let row =
            |top: f32, height: f32| Bounds::new(point(px(0.), px(top)), size(px(10.), px(height)));
        let view = row(100., 200.);
        assert_eq!(overshoot(row(150., 20.), view), px(0.));
        assert_eq!(overshoot(row(80., 20.), view), px(-20.));
        assert_eq!(overshoot(row(290., 20.), view), px(10.));
        assert_eq!(overshoot(row(150., 400.), view), px(50.), "its top stays");
    }

    #[gpui_kit::test]
    fn a_walk_starts_at_the_chosen_row_and_stays_near_one_that_goes(cx: &mut TestAppContext) {
        cx.update(|cx| {
            let mut walk = Walk::new(cx);
            walk.lay(vec![1, 2, 3], Some(2), false);
            assert_eq!(walk.here(), Some(2));
            walk.step("down");
            walk.lay(vec![1, 2, 3], Some(1), true);
            assert_eq!(walk.here(), Some(3), "the keyboard is on it");
            walk.lay(vec![1, 2], None, true);
            assert_eq!(walk.here(), Some(2), "the row went away");
            walk.lay(vec![1, 2], None, false);
            assert_eq!(walk.here(), Some(2), "it is found where it was left");
            walk.lay(vec![1, 2], Some(1), false);
            assert_eq!(walk.here(), Some(1), "another row was opened");
            walk.lay(Vec::new(), None, true);
            assert_eq!(walk.here(), None);
        });
    }
}
