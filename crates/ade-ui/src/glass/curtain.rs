use std::cell::Cell;
use std::rc::Rc;
use std::sync::Arc;

use ade_devices::live::{Area, Place, Turn};
use gpui_kit::component::ActiveTheme;
use gpui_kit::prelude::*;
use gpui_kit::{
    App, BorderStyle, Bounds, ContentMask, Corners, Edges, Font, Hsla, PathBuilder, Pixels, Point,
    RenderImage, SharedString, TextAlign, TextRun, Window, canvas, font, point, quad,
    transparent_black,
};

use super::body::Family;
use super::draw::{Laid, Paints};
use crate::fill;
use crate::tokens::before as shape;
use crate::tokens::cursor::size as mark;
use crate::tokens::{device, radius};

#[derive(Clone)]
pub struct Curtain {
    pub before: Option<Arc<RenderImage>>,
    pub after: Option<Arc<RenderImage>>,
    pub size: (u32, u32),
    pub share: f32,
    pub places: Vec<Area>,
    pub words: (&'static str, &'static str),
    pub is_keyed: bool,
}

pub type Hung = Rc<Cell<Option<Bounds<Pixels>>>>;

#[derive(Clone)]
struct Inks {
    place: Hsla,
    line: Hsla,
    edge: Hsla,
    ground: Hsla,
    hair: Hsla,
    text: Hsla,
    face: Font,
}

fn hangs(image: &Arc<RenderImage>, at: Bounds<Pixels>, window: &mut Window) {
    let painted = window.paint_image(at, at, Corners::default(), Arc::clone(image), 0, false);
    if let Err(error) = painted {
        tracing::debug!(%error, "a look was not painted");
    }
}

fn boxed(
    bounds: Bounds<Pixels>,
    corner: Pixels,
    ground: Hsla,
    line: (Pixels, Hsla),
) -> gpui_kit::PaintQuad {
    quad(
        bounds,
        Corners::all(corner),
        ground,
        Edges::all(line.0),
        line.1,
        BorderStyle::Solid,
    )
}

fn frames(laid: &Laid, area: Area, inks: &Inks, window: &mut Window) {
    let gap = point(mark::FRAME_GAP, mark::FRAME_GAP);
    let from = laid.point_of(Place::new(area.left, area.top)) - gap;
    let to = laid.point_of(Place::new(area.left + area.width, area.top + area.height)) + gap;
    let bounds = Bounds::from_corners(from, to).intersect(&laid.picture);
    let hair = point(mark::HAIR, mark::HAIR);
    let around = Bounds::from_corners(bounds.origin - hair, bounds.bottom_right() + hair);
    let edge = inks.edge.opacity(mark::FAINT);
    let none = transparent_black();
    window.paint_quad(boxed(around, radius::MD, none, (mark::HAIR, edge)));
    window.paint_quad(boxed(bounds, radius::MD, none, (mark::FRAME, inks.place)));
}

fn grip(at: Point<Pixels>, is_keyed: bool, inks: &Inks, window: &mut Window) {
    let half = shape::GRIP / 2.;
    let round = Bounds::from_corners(at - point(half, half), at + point(half, half));
    let edge = match is_keyed {
        true => (mark::FRAME, inks.place),
        false => (mark::HAIR, inks.hair),
    };
    window.paint_quad(boxed(round, half, inks.ground, edge));
    for side in [-1., 1.] {
        let mut chevron = PathBuilder::stroke(mark::EDGE);
        let (tip, tail) = (shape::CHEVRON.0 * side, shape::CHEVRON.1 * side);
        chevron.move_to(at + point(tail, -shape::CHEVRON.2));
        chevron.line_to(at + point(tip, Pixels::ZERO));
        chevron.line_to(at + point(tail, shape::CHEVRON.2));
        if let Ok(chevron) = chevron.build() {
            window.paint_path(chevron, inks.text);
        }
    }
}

fn says(
    word: &'static str,
    is_left: bool,
    picture: Bounds<Pixels>,
    inks: &Inks,
    window: &mut Window,
    cx: &mut App,
) {
    let run = TextRun {
        len: word.len(),
        font: inks.face.clone(),
        color: inks.text,
        background_color: None,
        underline: None,
        strikethrough: None,
    };
    let word = SharedString::from(word);
    let line = window
        .text_system()
        .shape_line(word, mark::TEXT, &[run], None);
    let (across, down) = mark::PAD;
    let extent = gpui_kit::size(line.width + across * 2., mark::LINE + down * 2.);
    let top = picture.bottom() - shape::WORD_INSET - extent.height;
    let left = match is_left {
        true => picture.left() + shape::WORD_INSET,
        false => picture.right() - shape::WORD_INSET - extent.width,
    };
    let chip = Bounds::new(point(left, top), extent);
    window.paint_quad(boxed(
        chip,
        radius::MD,
        inks.ground,
        (mark::HAIR, inks.hair),
    ));
    let at = chip.origin + point(across, down);
    let painted = line.paint(at, mark::LINE, TextAlign::Left, None, window, cx);
    if let Err(error) = painted {
        tracing::debug!(%error, "a word on a look was not painted");
    }
}

impl Curtain {
    fn paint(&self, laid: &Laid, window: &mut Window, cx: &App) {
        let picture = laid.picture;
        let ground = fill::bezel(cx);
        window.paint_quad(gpui_kit::fill(picture, ground));
        if let Some(after) = &self.after {
            hangs(after, picture, window);
        }
        let Some(before) = &self.before else {
            return;
        };
        let hem = picture.left() + picture.size.width * self.share;
        let bounds = Bounds::from_corners(picture.origin, point(hem, picture.bottom()));
        window.with_content_mask(Some(ContentMask { bounds }), |window| {
            hangs(before, picture, window);
        });
    }

    fn paint_above(&self, laid: &Laid, inks: &Inks, window: &mut Window, cx: &mut App) {
        for place in &self.places {
            frames(laid, *place, inks, window);
        }
        if self.before.is_none() {
            return;
        }
        let picture = laid.picture;
        let hem = picture.left() + picture.size.width * self.share;
        let half = shape::HEM / 2.;
        let line = |half: Pixels| {
            Bounds::from_corners(
                point(hem - half, picture.top()),
                point(hem + half, picture.bottom()),
            )
        };
        window.paint_quad(gpui_kit::fill(line(half + mark::HAIR), inks.edge));
        window.paint_quad(gpui_kit::fill(line(half), inks.line));
        let (before, after) = self.words;
        if self.share > shape::WORD_ROOM {
            says(before, true, picture, inks, window, cx);
        }
        if self.share < 1. - shape::WORD_ROOM {
            says(after, false, picture, inks, window, cx);
        }
        grip(point(hem, picture.center().y), self.is_keyed, inks, window);
    }
}

pub fn curtain(platform: &str, curtain: Curtain, hung: Hung, cx: &App) -> impl IntoElement + use<> {
    let family = Family::of(platform);
    let theme = cx.theme();
    let size = curtain.size;
    let held = match family != Family::Page && size.0 > size.1 {
        true => Turn::Quarter,
        false => Turn::Upright,
    };
    let body = family.body(size);
    let paints = Paints {
        behind: theme.background,
        bezel: fill::bezel(cx),
        mark: theme.input,
        outline: theme.input,
        thick: device::OUTLINE,
    };
    let inks = Inks {
        place: theme.ring,
        line: fill::finger(cx).alpha(1.),
        edge: fill::finger_edge(cx),
        ground: theme.popover,
        hair: theme.input,
        text: theme.foreground,
        face: font(theme.font_family.clone()),
    };
    canvas(
        move |bounds, window, _| {
            let laid = Laid::in_room(bounds, window.scale_factor(), &body, size, held);
            hung.set(laid.map(|laid| laid.picture));
            laid
        },
        move |_, laid, window, cx| {
            if let Some(laid) = laid {
                curtain.paint(&laid, window, cx);
                laid.paint_body(&body, held, paints, window);
                curtain.paint_above(&laid, &inks, window, cx);
            }
        },
    )
    .size_full()
}
