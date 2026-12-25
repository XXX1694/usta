use std::time::Duration;

use ade_release::Release;
use gpui_kit::component::ActiveTheme as _;
use gpui_kit::prelude::*;
use gpui_kit::{
    App, BorderStyle, Bounds, Corners, Edges, Pixels, Point, TestSupportExt, Window, canvas, div,
    fill, point, quad, size, transparent_black,
};

use super::known::{known, shown_release};
use crate::feather::{Mood, paint_at};
use crate::ids;
use crate::motion::{Edge, opened};
use crate::theme::layout;
use crate::tokens::feather::{LARGE, LINE_RADIUS};
use crate::tokens::motion::{
    FEATHER_GROWS, FOLDED, FOLDS_AFTER, LINE_FADES, LINE_GONE, OPENS, UNFOLDED,
};
use crate::tokens::size as measure;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Way {
    Folds,
    Unfolds,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Frame {
    way: Way,
    passed: Duration,
}

fn share(passed: Duration, from: Duration, to: Duration) -> f32 {
    let whole = to.saturating_sub(from).as_secs_f32();
    (passed.saturating_sub(from).as_secs_f32() / whole).min(1.0)
}

fn between(from: Pixels, to: Pixels, share: f32) -> Pixels {
    from + (to - from) * share
}

impl Frame {
    pub(super) fn new(way: Way, passed: Duration) -> Option<Self> {
        let is_over = way == Way::Unfolds && passed >= UNFOLDED;
        (!is_over).then_some(Self { way, passed })
    }

    fn moves(self) -> bool {
        self.way == Way::Unfolds || self.passed < FOLDED
    }

    fn folded(self) -> f32 {
        match self.way {
            Way::Folds => 1.0 - Edge::leaving(self.passed.saturating_sub(FOLDS_AFTER)).opened,
            Way::Unfolds => 1.0 - opened(self.passed),
        }
    }

    pub(super) fn is_folding(self) -> bool {
        self.way == Way::Folds
    }

    pub(super) fn words(self) -> f32 {
        match self.way {
            Way::Folds => 1.0 - share(self.passed, Duration::ZERO, FOLDS_AFTER),
            Way::Unfolds => 1.0,
        }
    }

    fn feather(self) -> f32 {
        match self.way {
            Way::Folds => opened(self.passed.saturating_sub(FEATHER_GROWS)),
            Way::Unfolds => 1.0 - opened(self.passed),
        }
    }

    fn feather_seen(self) -> f32 {
        match self.way {
            Way::Folds => 1.0,
            Way::Unfolds => 1.0 - share(self.passed, OPENS, UNFOLDED),
        }
    }

    fn line_seen(self) -> f32 {
        match self.way {
            Way::Folds if self.passed < FOLDS_AFTER => 0.0,
            Way::Folds => 1.0 - share(self.passed, LINE_FADES, LINE_GONE),
            Way::Unfolds => 1.0 - share(self.passed, Duration::ZERO, OPENS),
        }
    }

    fn inner(self, whole: Bounds<Pixels>, around: Point<Pixels>) -> Bounds<Pixels> {
        let small = Bounds::centered_at(around, size(LARGE, LARGE));
        let share = self.folded();
        let toward = |from: Point<Pixels>, to: Point<Pixels>| {
            point(between(from.x, to.x, share), between(from.y, to.y, share))
        };
        Bounds::from_corners(
            toward(whole.origin, small.origin),
            toward(whole.bottom_right(), small.bottom_right()),
        )
    }
}

fn outside(whole: Bounds<Pixels>, inner: Bounds<Pixels>) -> [Bounds<Pixels>; 4] {
    let (from, to) = (whole.origin, whole.bottom_right());
    let (left, right) = (inner.left(), inner.right());
    [
        Bounds::from_corners(from, point(to.x, inner.top())),
        Bounds::from_corners(point(from.x, inner.bottom()), to),
        Bounds::from_corners(point(from.x, inner.top()), point(left, inner.bottom())),
        Bounds::from_corners(point(right, inner.top()), point(to.x, inner.bottom())),
    ]
}

pub(crate) fn frame(window: &mut Window, cx: &App) -> Option<impl IntoElement + use<>> {
    let own = known(cx)?;
    let frame = own.frame(cx)?;
    let around = own.stands_at(window);
    let release = match frame.way {
        Way::Folds => shown_release(cx)?,
        Way::Unfolds => own.here()?.clone(),
    };
    if frame.moves() {
        window.request_animation_frame();
    }
    let painted = canvas(
        |_, _, _| (),
        move |whole, (), window, cx| paint(&release, frame, whole, around, window, cx),
    );
    Some(
        div()
            .id(ids::RELEASE_FRAME)
            .absolute()
            .top_0()
            .left_0()
            .size_full()
            .occlude()
            .child(painted.size_full())
            .test_support(),
    )
}

fn paint(
    release: &Release,
    frame: Frame,
    whole: Bounds<Pixels>,
    around: Point<Pixels>,
    window: &mut Window,
    cx: &App,
) {
    let inner = frame.inner(whole, around);
    let theme = cx.theme();
    for part in outside(whole, inner) {
        window.paint_quad(fill(part, theme.background));
    }
    window.paint_quad(quad(
        inner,
        Corners::all(LINE_RADIUS),
        transparent_black(),
        Edges::all(layout::HAIRLINE),
        theme.border.opacity(frame.line_seen()),
        BorderStyle::Solid,
    ));
    let extent = between(measure::LOGO.px(), LARGE, frame.feather());
    let place = Bounds::centered_at(around, size(extent, extent));
    paint_at(
        release,
        place,
        Mood::Whole,
        frame.feather_seen(),
        window,
        cx,
    );
}

#[cfg(test)]
mod tests {
    use gpui_kit::px;

    use super::*;

    fn at(way: Way, passed: u64) -> Frame {
        Frame {
            way,
            passed: Duration::from_millis(passed),
        }
    }

    fn window() -> (Bounds<Pixels>, Point<Pixels>) {
        let whole = Bounds::new(Point::default(), size(px(1_440.), px(900.)));
        (whole, point(px(34.), px(836.)))
    }

    #[test]
    fn the_window_folds_into_the_feather_and_the_feather_stands() {
        let (whole, around) = window();
        assert_eq!(at(Way::Folds, 60).inner(whole, around), whole);
        let middle = at(Way::Folds, 150).inner(whole, around);
        let shut = 1.0 - Edge::leaving(Duration::from_millis(90)).opened;
        let wanted = 34.0 + 28.0 + (1_440.0 - 34.0 - 28.0) * (1.0 - shut);
        assert!((f32::from(middle.right()) - wanted).abs() < 4.0);
        let small = at(Way::Folds, 433).inner(whole, around);
        assert_eq!(small.size, size(LARGE, LARGE));
        assert_eq!(small.center(), around);
        assert_eq!(at(Way::Folds, 300).feather(), 0.0);
        assert_eq!(at(Way::Folds, 790).feather(), 1.0);
        assert_eq!(at(Way::Folds, 600).line_seen(), 0.0);
    }

    #[test]
    fn a_new_window_opens_out_of_the_feather_and_leaves_nothing_over_itself() {
        let (whole, around) = window();
        let first = at(Way::Unfolds, 0);
        assert_eq!(first.inner(whole, around).size, size(LARGE, LARGE));
        assert_eq!((first.feather(), first.feather_seen()), (1.0, 1.0));
        let last = at(Way::Unfolds, 430);
        assert_eq!(last.inner(whole, around), whole);
        assert_eq!((last.feather(), last.line_seen()), (0.0, 0.0));
        assert!(Frame::new(Way::Unfolds, Duration::from_millis(599)).is_some());
        assert_eq!(Frame::new(Way::Unfolds, Duration::from_millis(600)), None);
    }

    #[test]
    fn the_black_around_the_frame_has_no_gaps() {
        let (whole, around) = window();
        for passed in (0..800).step_by(16) {
            let inner = at(Way::Folds, passed).inner(whole, around);
            let area = |it: &Bounds<Pixels>| f32::from(it.size.width) * f32::from(it.size.height);
            let sum: f32 = outside(whole, inner).iter().map(area).sum();
            assert!((sum + area(&inner) - area(&whole)).abs() < 2.0, "{passed}");
        }
    }
}
