use ade_devices::live::{Area, Place};
use gpui_kit::component::ActiveTheme;
use gpui_kit::{
    App, BorderStyle, Bounds, Corners, Edges, Hsla, PathBuilder, Pixels, Point, ShapedLine,
    SharedString, TextAlign, TextRun, Window, font, point, px, quad, transparent_black,
};

use super::label;
use super::marks::{Mark, Tone};
use super::track::Shown;
use crate::agent_look::{arrow, head};
use crate::glass::draw::Laid;
use crate::tokens::cursor::size;
use crate::tokens::radius;

const ELLIPSIS: &str = "…";
const INSIDE_A_CORNER: f32 = 0.3;

#[derive(Clone, Copy)]
enum Verdict {
    Passed,
    Failed,
}

impl Verdict {
    fn of(tone: Tone) -> Option<Self> {
        match tone {
            Tone::Plain => None,
            Tone::Good => Some(Verdict::Passed),
            Tone::Bad => Some(Verdict::Failed),
        }
    }

    fn strokes(self) -> &'static [&'static [(f32, f32)]] {
        match self {
            Verdict::Passed => &[&[(-0.8, 0.05), (-0.25, 0.6), (0.8, -0.55)]],
            Verdict::Failed => &[&[(-0.6, -0.6), (0.6, 0.6)], &[(0.6, -0.6), (-0.6, 0.6)]],
        }
    }

    fn paint(self, middle: Point<Pixels>, ink: Hsla, window: &mut Window) {
        let half = size::SIGN / 2.;
        for corners in self.strokes() {
            let mut line = PathBuilder::stroke(size::EDGE);
            let mut corners = corners
                .iter()
                .map(|(x, y)| middle + point(half * *x, half * *y));
            if let Some(first) = corners.next() {
                line.move_to(first);
            }
            corners.for_each(|corner| line.line_to(corner));
            if let Ok(line) = line.build() {
                window.paint_path(line, ink);
            }
        }
    }
}

pub(super) struct Inks {
    text: Hsla,
    good: Hsla,
    bad: Hsla,
    surface: Hsla,
    line: Hsla,
    edge: Hsla,
    face: gpui_kit::Font,
}

impl Inks {
    pub(super) fn of(cx: &App) -> Self {
        let theme = cx.theme();
        Self {
            text: theme.foreground,
            good: theme.success,
            bad: theme.danger,
            surface: theme.popover,
            line: theme.input,
            edge: theme.background,
            face: font(theme.font_family.clone()),
        }
    }
}

pub(super) struct Easel<'a> {
    pub laid: Laid,
    pub inks: &'a Inks,
    pub is_silent: bool,
}

fn square(middle: Point<Pixels>, half: Pixels) -> Bounds<Pixels> {
    Bounds::new(
        middle - point(half, half),
        gpui_kit::size(half * 2., half * 2.),
    )
}

fn outline(
    bounds: Bounds<Pixels>,
    corner: Pixels,
    width: Pixels,
    ink: Hsla,
) -> gpui_kit::PaintQuad {
    quad(
        bounds,
        Corners::all(corner),
        transparent_black(),
        Edges::all(width),
        ink,
        BorderStyle::Solid,
    )
}

impl Easel<'_> {
    fn within(&self) -> Bounds<Pixels> {
        let by = (self.laid.corner * INSIDE_A_CORNER).max(size::FRAME_GAP);
        let picture = self.laid.picture;
        Bounds::new(
            picture.origin + point(by, by),
            picture.size - gpui_kit::size(by * 2., by * 2.),
        )
    }

    fn bounds(&self, area: Area) -> Bounds<Pixels> {
        let picture = self.laid.picture;
        let at = self.laid.point_of(Place::new(area.left, area.top));
        let extent = gpui_kit::size(
            picture.size.width * area.width,
            picture.size.height * area.height,
        );
        let gap = size::FRAME_GAP;
        Bounds::new(
            at - point(gap, gap),
            extent + gpui_kit::size(gap * 2., gap * 2.),
        )
        .intersect(&picture)
    }

    pub(super) fn paint(&self, shown: &[Shown], window: &mut Window, cx: &mut App) {
        for one in shown {
            for (mark, share) in &one.marks {
                self.mark(*mark, *share, one, window, cx);
            }
        }
        for one in shown {
            self.arrow(one, window, cx);
        }
        if self.is_silent {
            return;
        }
        let mut labels = Vec::new();
        for (at, one) in shown.iter().enumerate() {
            let others = shown.iter().enumerate().filter(|(other, _)| *other != at);
            let taken: Vec<Bounds<Pixels>> = others
                .flat_map(|(_, other)| self.kept_by(other))
                .chain(labels.iter().copied())
                .collect();
            labels.push(self.label(one, &taken, window, cx));
        }
    }

    fn kept_by(&self, other: &Shown) -> impl Iterator<Item = Bounds<Pixels>> {
        let (width, height) = size::ARROW;
        let arrow = Bounds::new(
            self.laid.point_of(other.ends),
            gpui_kit::size(width, height),
        );
        let element = other.target.map(|area| self.bounds(area));
        std::iter::once(arrow).chain(element)
    }

    fn mark(&self, mark: Mark, share: f32, by: &Shown, window: &mut Window, cx: &App) {
        let own = by.sign.ink(cx);
        let ink = own.opacity(by.alpha);
        match mark {
            Mark::Frame { area, failed } => {
                let ink = if failed { self.inks.bad } else { own };
                let bounds = self.bounds(area);
                let around = Bounds::new(
                    bounds.origin - point(size::HAIR, size::HAIR),
                    bounds.size + gpui_kit::size(size::HAIR * 2., size::HAIR * 2.),
                );
                let edge = self.inks.edge.opacity(share * size::FAINT);
                let corner = radius::MD + size::HAIR;
                window.paint_quad(outline(around, corner, size::HAIR, edge));
                window.paint_quad(outline(bounds, radius::MD, size::FRAME, ink.opacity(share)));
            }
            Mark::Press { at } => {
                let (least, most) = size::PRESS;
                let half = least + (most - least) * share;
                let ring = square(self.laid.point_of(at), half);
                let ink = ink.opacity(1. - share);
                window.paint_quad(outline(ring, half, size::FRAME, ink));
            }
            Mark::Trail { from, to } => self.trail(from, to, ink.opacity(share), window),
            Mark::Step { at, to } => self.step(at, to, ink.opacity(share), window),
        }
    }

    fn step(&self, at: Place, to: Place, ink: Hsla, window: &mut Window) {
        let (at, to) = (self.laid.point_of(at), self.laid.point_of(to));
        let mut line = PathBuilder::stroke(size::HAIR);
        line.move_to(at);
        line.line_to(to);
        if let Ok(line) = line.build() {
            window.paint_path(line, ink);
        }
        let dot = quad(
            square(at, size::STEP),
            Corners::all(size::STEP),
            ink,
            Edges::all(px(0.)),
            transparent_black(),
            BorderStyle::Solid,
        );
        window.paint_quad(dot);
    }

    fn trail(&self, from: Place, to: Place, ink: Hsla, window: &mut Window) {
        let (start, end) = (self.laid.point_of(from), self.laid.point_of(to));
        let way = point(f32::from(end.x - start.x), f32::from(end.y - start.y));
        let long = way.x.hypot(way.y);
        if long < f32::from(size::HEAD) {
            return;
        }
        let back = f32::from(size::HEAD) * 1.2 / long;
        let neck = end - point(px(way.x * back), px(way.y * back));
        let mut line = PathBuilder::stroke(size::TRAIL);
        line.move_to(start);
        line.line_to(neck);
        if let Ok(line) = line.build() {
            window.paint_path(line, ink);
        }
        if let Some(tip) = head(end, way) {
            window.paint_path(tip, ink);
        }
    }

    fn arrow(&self, one: &Shown, window: &mut Window, cx: &App) {
        let tip = self.laid.point_of(one.tip);
        let edge = f32::from(size::EDGE);
        let around = [(-edge, 0.), (edge, 0.), (0., -edge), (0., edge)];
        for (x, y) in around {
            if let Some(shape) = arrow(tip + point(px(x), px(y)), one.scale) {
                window.paint_path(shape, self.inks.edge.opacity(one.alpha));
            }
        }
        if let Some(shape) = arrow(tip, one.scale) {
            window.paint_path(shape, one.sign.ink(cx).opacity(one.alpha));
        }
    }

    fn label(
        &self,
        one: &Shown,
        taken: &[Bounds<Pixels>],
        window: &mut Window,
        cx: &mut App,
    ) -> Bounds<Pixels> {
        let within = self.within();
        let (across, down) = size::PAD;
        let bare = across * 2. + size::SIGN;
        let tone = one.said.as_ref().map(|(_, tone)| *tone);
        let ink = match tone {
            Some(Tone::Good) => self.inks.good,
            Some(Tone::Bad) => self.inks.bad,
            _ => self.inks.text,
        };
        let verdict = tone.and_then(Verdict::of);
        let after = verdict.map_or(across, |_| across * 2. + size::SIGN);
        let room = within.size.width - bare - after;
        let ink = ink.opacity(one.alpha);
        let line = |words: &str| self.fitted(words, room, ink, window);
        let wide = |line: &Option<ShapedLine>| {
            line.as_ref().map_or(bare, |line| bare + line.width + after)
        };
        let whole = wide(&line(&one.whole).filter(|_| one.said.is_some()));
        let line = one.said.as_ref().and_then(|(words, _)| line(words));
        let height = size::LINE + down * 2.;
        let extent = gpui_kit::size(whole, height);
        let target = one.target.map(|area| self.bounds(area));
        let (tip, ends) = (self.laid.point_of(one.tip), self.laid.point_of(one.ends));
        let settled = label::place(extent, ends, target, taken, within);
        let place = label::clamped(settled.origin + (tip - ends), extent, within);
        let place = Bounds::new(place.origin, gpui_kit::size(wide(&line), height));
        window.paint_quad(quad(
            place,
            Corners::all(radius::MD),
            self.inks.surface.opacity(one.alpha),
            Edges::all(px(1.)),
            self.inks.line.opacity(one.alpha),
            BorderStyle::Solid,
        ));
        let sign = point(place.left() + across + size::SIGN / 2., place.center().y);
        if let Some(shape) = one.sign.path(sign, size::SIGN) {
            window.paint_path(shape, one.sign.ink(cx).opacity(one.alpha));
        }
        if let Some(mark) = verdict.filter(|_| line.is_some()) {
            let middle = point(place.right() - across - size::SIGN / 2., place.center().y);
            mark.paint(middle, ink, window);
        }
        if let Some(line) = line {
            let at = point(place.left() + bare, place.top() + down);
            let painted = line.paint(at, size::LINE, TextAlign::Left, None, window, cx);
            if let Err(error) = painted {
                tracing::debug!(%error, "the words of an agent were not painted");
            }
        }
        settled
    }

    fn fitted(&self, words: &str, room: Pixels, ink: Hsla, window: &Window) -> Option<ShapedLine> {
        let shaped = |text: String| {
            let run = TextRun {
                len: text.len(),
                font: self.inks.face.clone(),
                color: ink,
                background_color: None,
                underline: None,
                strikethrough: None,
            };
            let text = SharedString::from(text);
            window
                .text_system()
                .shape_line(text, size::TEXT, &[run], None)
        };
        let whole = shaped(words.to_owned());
        if whole.width <= room {
            return Some(whole);
        }
        let letters: Vec<char> = words.chars().collect();
        let share = (f32::from(room) / f32::from(whole.width)).clamp(0., 1.);
        let mut kept = (letters.len() as f32 * share) as usize;
        while kept > 0 {
            let start: String = letters[..kept].iter().collect();
            let line = shaped(format!("{}{ELLIPSIS}", start.trim_end()));
            if line.width <= room {
                return Some(line);
            }
            kept -= 1;
        }
        None
    }
}
