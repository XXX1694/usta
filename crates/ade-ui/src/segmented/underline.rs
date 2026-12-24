use std::cell::Cell;
use std::panic::Location;
use std::rc::Rc;
use std::time::Instant;

use gpui_kit::component::ActiveTheme;
use gpui_kit::prelude::*;
use gpui_kit::{
    App, Bounds, Element, ElementId, Entity, GlobalElementId, InspectorElementId, LayoutId, Pixels,
    Position, Style, Window, canvas, fill, point, px, relative, size,
};

use crate::motion::{now, opened};
use crate::theme::layout;
use crate::tokens::space;

type Place = Rc<Cell<Option<Bounds<Pixels>>>>;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Reach {
    left: Pixels,
    width: Pixels,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Glide {
    chosen: usize,
    from: Reach,
    shown: Reach,
    since: Option<Instant>,
}

impl Glide {
    fn follow(&mut self, chosen: usize, to: Reach, now: Instant, still: bool) -> bool {
        if self.chosen != chosen {
            (self.chosen, self.from, self.since) = (chosen, self.shown, Some(now));
        }
        let share = match self.since.filter(|_| !still) {
            Some(since) => opened(now.saturating_duration_since(since)),
            None => 1.0,
        };
        let between = |from: Pixels, to: Pixels| from + (to - from) * share;
        self.shown = Reach {
            left: between(self.from.left, to.left),
            width: between(self.from.width, to.width),
        };
        if share >= 1.0 {
            self.since = None;
        }
        self.since.is_some()
    }
}

#[derive(Clone, Default)]
pub(super) struct Marked(Place);

pub(super) struct Underline {
    id: ElementId,
    chosen: usize,
    marked: Marked,
}

impl Marked {
    pub(super) fn word(&self, pad: Pixels) -> impl IntoElement + use<> {
        let place = Rc::clone(&self.0);
        canvas(
            move |bounds, _, _| place.set(Some(bounds)),
            |_, (), _, _| (),
        )
        .absolute()
        .left(pad)
        .right(pad)
        .bottom(space::S0_5)
        .h(layout::HAIRLINE)
    }

    pub(super) fn underline(self, id: ElementId, chosen: usize) -> Underline {
        Underline {
            id,
            chosen,
            marked: self,
        }
    }
}

impl Element for Underline {
    type RequestLayoutState = Entity<Option<Glide>>;
    type PrepaintState = Option<Bounds<Pixels>>;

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
        let state = window.use_keyed_state(self.id.clone(), cx, |_, _| None);
        let mut style = Style {
            position: Position::Absolute,
            size: size(relative(1.).into(), relative(1.).into()),
            ..Style::default()
        };
        style.inset.left = px(0.).into();
        style.inset.top = px(0.).into();
        (window.request_layout(style, [], cx), state)
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        state: &mut Self::RequestLayoutState,
        window: &mut Window,
        cx: &mut App,
    ) -> Option<Bounds<Pixels>> {
        let word = self.marked.0.get()?;
        let to = Reach {
            left: word.left() - bounds.left(),
            width: word.size.width,
        };
        let (chosen, now, still) = (self.chosen, now(cx), cx.reduce_motion());
        let (shown, moves) = state.update(cx, |glide, _| {
            let glide = glide.get_or_insert(Glide {
                chosen,
                from: to,
                shown: to,
                since: None,
            });
            let moves = glide.follow(chosen, to, now, still);
            (glide.shown, moves)
        });
        if moves {
            window.request_animation_frame();
        }
        let corner = point(bounds.left() + shown.left, word.top());
        Some(Bounds::new(corner, size(shown.width, word.size.height)))
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut Self::RequestLayoutState,
        line: &mut Option<Bounds<Pixels>>,
        window: &mut Window,
        cx: &mut App,
    ) {
        if let Some(line) = line {
            window.paint_quad(fill(*line, cx.theme().foreground));
        }
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::*;

    const fn reach(left: f32, width: f32) -> Reach {
        Reach {
            left: px(left),
            width: px(width),
        }
    }

    #[test]
    fn the_line_glides_to_another_word_and_follows_its_own_at_once() {
        let start = Instant::now();
        let after = |millis| start + Duration::from_millis(millis);
        let mut glide = Glide {
            chosen: 0,
            from: reach(0., 50.),
            shown: reach(0., 50.),
            since: None,
        };
        assert!(!glide.follow(0, reach(0., 58.), start, false));
        assert_eq!(glide.shown, reach(0., 58.), "its word grew by a digit");
        assert!(glide.follow(2, reach(200., 40.), start, false));
        assert_eq!(glide.shown, reach(0., 58.));
        assert!(glide.follow(2, reach(200., 40.), after(100), false));
        let half_way = glide.shown;
        assert!(half_way.left > px(80.) && half_way.left < px(180.));
        assert!(glide.follow(1, reach(90., 60.), after(100), false));
        assert_eq!(glide.shown, half_way, "it turns round where it is");
        assert!(!glide.follow(1, reach(90., 60.), after(531), false));
        assert_eq!(glide.shown, reach(90., 60.));
        assert!(!glide.follow(0, reach(0., 58.), after(600), true));
        assert_eq!(glide.shown, reach(0., 58.), "reduce motion: at once");
    }
}
