use ade_devices::live::{Area, Place};
use ade_words as say;
use gpui_kit::component::ActiveTheme;
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, App, BorderStyle, Bounds, ContentMask, Context, Corners, CursorStyle, Edges, Hsla,
    MouseButton, PaintQuad, Pixels, Role, SharedString, TestSupportExt, Window, canvas, div, point,
    px, quad, transparent_black,
};

use super::label::{label, words_of};
use super::{Pointing, shape};
use crate::glass::draw::Laid;
use crate::motion::{now, progress};
use crate::tokens::cursor::size;
use crate::tokens::motion::{FAST, OPENS};
use crate::tokens::radius;
use crate::{fill, ids};

#[derive(Clone, Copy)]
pub(super) struct Inks {
    around: Hsla,
    frame: Hsla,
    edge: Hsla,
}

impl Inks {
    pub(super) fn of(shown: f32, cx: &App) -> Self {
        Self {
            around: cx.theme().overlay.opacity(shown * shape::AROUND),
            frame: fill::finger(cx).alpha(shown),
            edge: fill::finger_edge(cx).opacity(shown),
        }
    }
}

pub(super) fn cut_out(laid: &Laid, area: Area) -> Bounds<Pixels> {
    let corner = |x: f32, y: f32| laid.point_of(Place::new(x, y));
    let from = corner(area.left, area.top);
    let to = corner(area.left + area.width, area.top + area.height);
    Bounds::from_corners(from, to).intersect(&laid.picture)
}

pub(super) fn placed(laid: &Laid, area: Area) -> Bounds<Pixels> {
    let bare = cut_out(laid, area);
    let gap = point(size::FRAME_GAP, size::FRAME_GAP);
    let grown = Bounds::from_corners(bare.origin - gap, bare.bottom_right() + gap);
    grown.intersect(&laid.picture)
}

fn lined(
    bounds: Bounds<Pixels>,
    corner: Pixels,
    widths: impl Into<Edges<Pixels>>,
    ink: Hsla,
) -> PaintQuad {
    quad(
        bounds,
        Corners::all(corner),
        transparent_black(),
        widths,
        ink,
        BorderStyle::Solid,
    )
}

fn lit(framed: Bounds<Pixels>, scale: f32) -> Bounds<Pixels> {
    let line = framed.size.map(|side| (size::FRAME / 2.).min(side / 2.));
    let line = point(line.width, line.height);
    let on_whole_pixels = |at: Pixels| px((f32::from(at) * scale).round() / scale);
    Bounds::from_corners(
        (framed.origin + line).map(on_whole_pixels),
        (framed.bottom_right() - line).map(on_whole_pixels),
    )
}

fn shades(picture: Bounds<Pixels>, lit: Bounds<Pixels>) -> [Bounds<Pixels>; 4] {
    let (from, to) = (picture.origin, picture.bottom_right());
    let (begins, ends) = (lit.origin, lit.bottom_right());
    [
        Bounds::from_corners(from, point(to.x, begins.y)),
        Bounds::from_corners(point(from.x, ends.y), to),
        Bounds::from_corners(point(from.x, begins.y), point(begins.x, ends.y)),
        Bounds::from_corners(point(ends.x, begins.y), point(to.x, ends.y)),
    ]
}

fn shade(laid: &Laid, lit: Bounds<Pixels>, ink: Hsla, window: &mut Window) {
    for bounds in shades(laid.picture, lit) {
        window.with_content_mask(Some(ContentMask { bounds }), |window| {
            let whole = gpui_kit::fill(laid.picture, ink);
            window.paint_quad(whole.corner_radii(Corners::all(laid.corner)));
        });
    }
}

fn paint(laid: &Laid, area: Area, is_whole: bool, inks: Inks, window: &mut Window) {
    let bounds = placed(laid, area);
    if !is_whole {
        shade(
            laid,
            lit(bounds, window.scale_factor()),
            inks.around,
            window,
        );
    }
    let corner = match is_whole {
        true => laid.corner,
        false => radius::MD,
    };
    let around = Bounds::from_corners(
        bounds.origin - point(size::HAIR, size::HAIR),
        bounds.bottom_right() + point(size::HAIR, size::HAIR),
    );
    window.paint_quad(lined(around, corner, Edges::all(size::HAIR), inks.edge));
    window.paint_quad(lined(bounds, corner, Edges::all(size::FRAME), inks.frame));
}

impl Pointing {
    fn inks(&self, window: &Window, cx: &App) -> Inks {
        let framed = self.framed.as_ref();
        let since = framed.filter(|framed| framed.from.is_none());
        let shown = progress(true, since.map(|framed| framed.since), FAST, window, cx);
        Inks::of(shown, cx)
    }

    pub(super) fn shaded(
        &self,
        area: Option<Area>,
        is_whole: bool,
        inks: Inks,
    ) -> impl IntoElement + use<> {
        let (laid, room) = (self.laid.clone(), self.room.clone());
        canvas(
            move |bounds, _, _| room.set(Some(bounds)),
            move |_, (), window, _| {
                if let Some((laid, area)) = laid.get().zip(area) {
                    paint(&laid, area, is_whole, inks, window);
                }
            },
        )
        .absolute()
        .top_0()
        .left_0()
        .size_full()
    }

    fn spoken(&self) -> SharedString {
        let words = self.part().map(|part| match words_of(part) {
            (Some(name), kind) => format!("{name}, {kind}"),
            (None, kind) => kind.to_string(),
        });
        words.map_or_else(|| say::point::click_what_you_mean().into(), Into::into)
    }

    fn drawn(&self, window: &mut Window, cx: &mut Context<Self>) -> [Option<AnyElement>; 2] {
        let at = now(cx);
        let still = cx.reduce_motion();
        let area = self.framed_area(at, still);
        let glides = self.framed.as_ref().is_some_and(|framed| {
            framed.from.is_some() && at.saturating_duration_since(framed.since) < OPENS
        });
        if glides && !still {
            window.request_animation_frame();
        }
        let inks = self.inks(window, cx);
        let is_whole = self.framed.as_ref().is_some_and(|framed| framed.at == 0);
        let picture = self.shaded(area, is_whole, inks).into_any_element();
        let words = self
            .laid
            .get()
            .zip(area)
            .zip(self.room.get())
            .zip(self.part())
            .map(|(((laid, area), room), part)| label(part, &laid, area, room, window, cx));
        [Some(picture), words]
    }
}

impl Render for Pointing {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if !self.is_on {
            let shade = self.last_shade(window, cx);
            return div().children(shade).into_any_element();
        }
        let drawn = self.drawn(window, cx);
        div()
            .id(ids::pointing(&self.key))
            .absolute()
            .top_0()
            .left_0()
            .size_full()
            .overflow_hidden()
            .track_focus(&self.focus)
            .cursor(CursorStyle::Crosshair)
            .block_mouse_except_scroll()
            .role(Role::Button)
            .aria_label(self.spoken())
            .on_mouse_move(cx.listener(Self::moved_over))
            .on_hover(cx.listener(Self::left_by_the_pointer))
            .on_mouse_down(MouseButton::Left, cx.listener(Self::pressed))
            .on_key_down(cx.listener(Self::key_down))
            .children(drawn.into_iter().flatten())
            .test_support()
            .into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(left: f32, top: f32, right: f32, bottom: f32) -> Bounds<Pixels> {
        Bounds::from_corners(point(px(left), px(top)), point(px(right), px(bottom)))
    }

    #[test]
    fn only_what_is_framed_stays_light_wherever_it_stands() {
        let picture = at(10., 20., 110., 220.);
        for framed in [
            at(20., 150., 100., 170.),
            at(20., 30., 60., 50.),
            at(70., 100., 105., 130.),
            at(10., 215., 13., 220.),
            picture,
        ] {
            let lit = lit(framed, 1.);
            let shades = shades(picture, lit);
            for (x, y) in (0..100).flat_map(|x| (0..200).map(move |y| (x, y))) {
                let place = point(px(x as f32 + 10.5), px(y as f32 + 20.5));
                let shaded = shades.iter().filter(|it| it.contains(&place)).count();
                let is_lit = lit.contains(&place);
                assert_eq!(shaded, usize::from(!is_lit), "{place:?} of {framed:?}");
                assert!(!is_lit || framed.contains(&place));
            }
        }
    }

    #[test]
    fn the_shades_meet_on_whole_pixels_and_under_the_frame() {
        let framed = at(20.3, 150.6, 100.7, 170.2);
        for scale in [1., 2.] {
            let lit = lit(framed, scale);
            for (edge, frame) in [
                (lit.left(), framed.left()),
                (lit.top(), framed.top()),
                (lit.right(), framed.right()),
                (lit.bottom(), framed.bottom()),
            ] {
                let pixels = f32::from(edge) * scale;
                assert!((pixels - pixels.round()).abs() < 1e-3, "{edge:?}");
                assert!((edge - frame).abs() < size::FRAME, "{edge:?} {frame:?}");
            }
        }
    }
}
