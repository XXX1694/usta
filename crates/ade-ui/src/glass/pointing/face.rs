use ade_devices::Part;
use ade_devices::live::{Area, Place};
use ade_words as say;
use gpui_kit::component::{ActiveTheme, h_flex};
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, App, BorderStyle, Bounds, Context, Corners, CursorStyle, Edges, Hsla, MouseButton,
    PaintQuad, Pixels, Point, Role, SharedString, TestSupportExt, Window, canvas, div, point, quad,
    transparent_black,
};

use super::{Pointing, kind_of, shape};
use crate::glass::draw::Laid;
use crate::motion::{now, progress};
use crate::tokens::cursor::size;
use crate::tokens::motion::{FAST, OPENS};
use crate::tokens::{Type, radius, space};
use crate::{fill, ids};

#[derive(Clone, Copy)]
struct Inks {
    around: Hsla,
    frame: Hsla,
    edge: Hsla,
}

pub(super) fn cut_out(laid: &Laid, area: Area) -> Bounds<Pixels> {
    let corner = |x: f32, y: f32| laid.point_of(Place::new(x, y));
    let from = corner(area.left, area.top);
    let to = corner(area.left + area.width, area.top + area.height);
    Bounds::from_corners(from, to).intersect(&laid.picture)
}

fn placed(laid: &Laid, area: Area) -> Bounds<Pixels> {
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

fn paint(laid: &Laid, area: Area, is_whole: bool, inks: Inks, window: &mut Window) {
    let (picture, bounds) = (laid.picture, placed(laid, area));
    let widths = Edges {
        top: bounds.top() - picture.top(),
        right: picture.right() - bounds.right(),
        bottom: picture.bottom() - bounds.bottom(),
        left: bounds.left() - picture.left(),
    };
    if !is_whole {
        window.paint_quad(lined(picture, laid.corner, widths, inks.around));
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

fn words_of(part: &Part) -> (Option<SharedString>, SharedString) {
    let kind = match part.is_private {
        true => say::point::covered(kind_of(&part.role)),
        false => kind_of(&part.role).to_owned(),
    };
    let name = Some(part.name.clone()).filter(|name| !name.is_empty());
    (name.map(SharedString::from), kind.into())
}

fn label(part: &Part, laid: &Laid, area: Area, from: Point<Pixels>, cx: &App) -> AnyElement {
    let (picture, bounds) = (laid.picture, placed(laid, area));
    let inset = shape::LABEL_INSET;
    let (tall, away) = (shape::LABEL_TALL, shape::LABEL_AWAY);
    let is_below = bounds.bottom() + away + tall <= picture.bottom() - inset;
    let is_above = bounds.top() - away - tall >= picture.top() + inset;
    let top = match (is_below, is_above) {
        (true, _) => bounds.bottom() + away,
        (false, true) => bounds.top() - away - tall,
        (false, false) => bounds.bottom() - away - tall,
    };
    let (name, kind) = words_of(part);
    let theme = cx.theme();
    let words = h_flex()
        .id(ids::POINTED_LABEL)
        .absolute()
        .top(top - from.y)
        .h(tall)
        .px(space::S2)
        .gap(space::S2)
        .rounded(radius::MD)
        .bg(theme.popover)
        .border_1()
        .border_color(theme.input)
        .type_note()
        .children(name.map(|name| {
            div()
                .min_w_0()
                .truncate()
                .text_color(theme.foreground)
                .child(name)
        }))
        .child(
            div()
                .flex_none()
                .text_color(theme.muted_foreground)
                .child(kind),
        );
    let words = match bounds.center().x <= picture.center().x {
        true => {
            let left = bounds.left().max(picture.left() + inset);
            words
                .left(left - from.x)
                .max_w(picture.right() - inset - left)
        }
        false => {
            let right = bounds.right().min(picture.right() - inset);
            let wide = right - picture.left() - inset;
            let lane = h_flex()
                .absolute()
                .top(top - from.y)
                .left(picture.left() + inset - from.x)
                .w(wide)
                .h(tall)
                .justify_end();
            return lane
                .child(words.relative().top_0().max_w(wide).test_support())
                .into_any_element();
        }
    };
    words.test_support().into_any_element()
}

impl Pointing {
    fn inks(&self, window: &Window, cx: &App) -> Inks {
        let framed = self.framed.as_ref();
        let since = framed.filter(|framed| framed.from.is_none());
        let shown = progress(true, since.map(|framed| framed.since), FAST, window, cx);
        Inks {
            around: cx.theme().overlay.opacity(shown * shape::AROUND),
            frame: fill::finger(cx).alpha(shown),
            edge: fill::finger_edge(cx).opacity(shown),
        }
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
        let (laid, origin) = (self.laid.clone(), self.origin.clone());
        let picture = canvas(
            move |bounds, _, _| origin.set(Some(bounds.origin)),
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
        .into_any_element();
        let words = self
            .laid
            .get()
            .zip(area)
            .zip(self.origin.get())
            .zip(self.part())
            .map(|(((laid, area), from), part)| label(part, &laid, area, from, cx));
        [Some(picture), words]
    }
}

impl Render for Pointing {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if !self.is_on {
            return div().into_any_element();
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
