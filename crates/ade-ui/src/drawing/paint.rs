use ade_draw::write::{Piece, TIP, corners, head_points, parted, pieces};
use ade_draw::{Align, Area, Face, Figure, Ink, Kind, Mark, Part, Point as Spot, Shape};
use gpui_kit::assets::IconName;
use gpui_kit::{
    App, BorderStyle, Bounds, Corners, Edges, Hsla, PathBuilder, Pixels, Point, SharedString,
    TextAlign, TextRun, TransformationMatrix, Window, point, px, quad, size, transparent_black,
};

use super::ink::ink;
use super::ruler::Faces;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Show {
    pub ink: f32,
    pub drawn: f32,
}

impl Show {
    pub(super) const WHOLE: Self = Self {
        ink: 1.0,
        drawn: 1.0,
    };
}

pub(super) struct Easel<'a> {
    pub origin: Point<Pixels>,
    pub scale: f32,
    pub faces: &'a Faces,
}

const DASH: [f32; 2] = [4.0, 3.0];
const SEEN: f32 = 0.01;

pub(super) fn sign(kind: Kind) -> IconName {
    match kind {
        Kind::Service => IconName::Server,
        Kind::Database => IconName::Database,
        Kind::Queue => IconName::Layers,
        Kind::File => IconName::FileText,
        Kind::Person => IconName::User,
        Kind::Device => IconName::Smartphone,
        Kind::Outside => IconName::Globe,
        Kind::Code => IconName::CodeXml,
    }
}

impl Easel<'_> {
    pub(super) fn paint(
        &self,
        figure: &Figure,
        show: impl Fn(Part) -> Show,
        window: &mut Window,
        cx: &mut App,
    ) {
        for Mark { part, shape } in &figure.marks {
            let show = show(*part);
            if show.ink > SEEN && show.drawn > SEEN {
                self.mark(shape, show, window, cx);
            }
        }
    }

    pub(super) fn at(&self, spot: Spot) -> Point<Pixels> {
        point(
            self.origin.x + px(spot.x * self.scale),
            self.origin.y + px(spot.y * self.scale),
        )
    }

    pub(super) fn bounds(&self, area: Area) -> Bounds<Pixels> {
        Bounds::new(
            self.at(Spot::new(area.x, area.y)),
            size(px(area.width * self.scale), px(area.height * self.scale)),
        )
    }

    fn long(&self, value: f32) -> Pixels {
        px(value * self.scale)
    }

    fn mark(&self, shape: &Shape, show: Show, window: &mut Window, cx: &mut App) {
        let tint = |own: Ink, cx: &App| ink(own, cx).opacity(show.ink);
        match shape {
            Shape::Box {
                area,
                radius,
                fill,
                edge,
                dashed,
            } => {
                let clear = transparent_black();
                let line = if edge.is_some() { px(1.) } else { px(0.) };
                window.paint_quad(quad(
                    self.bounds(*area),
                    Corners::all(self.long(*radius)),
                    fill.map_or(clear, |own| tint(own, cx)),
                    Edges::all(line),
                    edge.map_or(clear, |own| tint(own, cx)),
                    if *dashed {
                        BorderStyle::Dashed
                    } else {
                        BorderStyle::Solid
                    },
                ));
            }
            Shape::Line {
                points,
                radius,
                ink: own,
                width,
                dashed,
                gap,
            } => {
                let shown = trimmed(points, show.drawn);
                let color = tint(*own, cx);
                for part in parted(&shown, *gap) {
                    self.line(&part, (*radius, *width, *dashed), color, window);
                }
            }
            Shape::Head {
                tip,
                towards,
                ink: own,
            } => {
                let color = ink(*own, cx).opacity(show.ink * late(show.drawn));
                self.filled(&head_points(*tip, *towards), color, window);
            }
            Shape::Fill {
                points,
                ink: own,
                strength,
            } => {
                let color = ink(*own, cx).opacity(show.ink * strength * late(show.drawn));
                self.filled(points, color, window);
            }
            Shape::Text {
                at,
                text,
                face,
                ink: own,
                align,
            } => {
                let color = ink(*own, cx).opacity(show.ink * late(show.drawn));
                self.text((*at, text, *face, *align), color, window, cx);
            }
            Shape::Sign {
                area,
                kind,
                ink: own,
            } => {
                let color = tint(*own, cx);
                let (bounds, path) = (self.bounds(*area), sign(*kind).path());
                let flat = TransformationMatrix::unit();
                if let Err(error) = window.paint_svg(bounds, path, None, flat, color, cx) {
                    tracing::debug!(%error, "the sign of a node was not painted");
                }
            }
            Shape::Dot {
                at,
                radius,
                ink: own,
                ring,
            } => {
                let color = ink(*own, cx).opacity(show.ink * late(show.drawn));
                self.disc(*at, *radius, color, window);
                if let Some(ring) = ring {
                    let color = ink(*ring, cx).opacity(show.ink * late(show.drawn));
                    self.ring(*at, radius + 2.5, color, window);
                }
            }
            Shape::Bar {
                area,
                end,
                ink: own,
            } => {
                let area = grown(*area, *end, show.drawn);
                let [one, two, three, four] = corners(area, *end);
                let corners = Corners {
                    top_left: self.long(one),
                    top_right: self.long(two),
                    bottom_right: self.long(three),
                    bottom_left: self.long(four),
                };
                debug_assert!(one <= TIP);
                window.paint_quad(quad(
                    self.bounds(area),
                    corners,
                    tint(*own, cx),
                    Edges::all(px(0.)),
                    transparent_black(),
                    BorderStyle::Solid,
                ));
            }
        }
    }

    fn line(
        &self,
        points: &[Spot],
        (radius, width, dashed): (f32, f32, bool),
        color: Hsla,
        window: &mut Window,
    ) {
        let thick = px((width * self.scale).max(1.0));
        let mut path = PathBuilder::stroke(thick);
        if dashed {
            path = path.dash_array(&DASH.map(|dash| self.long(dash)));
        }
        let half = if window.scale_factor() < 1.5 && width < 1.5 {
            px(0.5)
        } else {
            px(0.)
        };
        let at = |spot: Spot| {
            let at = self.at(spot);
            point(at.x + half, at.y + half)
        };
        for piece in pieces(points, radius) {
            match piece {
                Piece::Move(to) => path.move_to(at(to)),
                Piece::Line(to) => path.line_to(at(to)),
                Piece::Bend(by, to) => path.curve_to(at(to), at(by)),
            }
        }
        if let Ok(path) = path.build() {
            window.paint_path(path, color);
        }
    }

    fn filled(&self, points: &[Spot], color: Hsla, window: &mut Window) {
        let points: Vec<Point<Pixels>> = points.iter().map(|spot| self.at(*spot)).collect();
        let mut path = PathBuilder::fill();
        path.add_polygon(&points, true);
        if let Ok(path) = path.build() {
            window.paint_path(path, color);
        }
    }

    pub(super) fn disc(&self, at: Spot, radius: f32, color: Hsla, window: &mut Window) {
        let bounds = self.bounds(Area::around(at, radius * 2.0, radius * 2.0));
        window.paint_quad(quad(
            bounds,
            Corners::all(bounds.size.width / 2.),
            color,
            Edges::all(px(0.)),
            transparent_black(),
            BorderStyle::Solid,
        ));
    }

    fn ring(&self, at: Spot, radius: f32, color: Hsla, window: &mut Window) {
        let bounds = self.bounds(Area::around(at, radius * 2.0, radius * 2.0));
        window.paint_quad(quad(
            bounds,
            Corners::all(bounds.size.width / 2.),
            transparent_black(),
            Edges::all(px(1.5)),
            color,
            BorderStyle::Solid,
        ));
    }

    fn text(
        &self,
        (at, text, face, align): (Spot, &str, Face, Align),
        color: Hsla,
        window: &mut Window,
        cx: &mut App,
    ) {
        let run = TextRun {
            len: text.len(),
            font: self.faces.font(face),
            color,
            background_color: None,
            underline: None,
            strikethrough: None,
        };
        let line = window.text_system().clone().shape_line(
            SharedString::from(text.to_owned()),
            self.long(face.size()),
            &[run],
            None,
        );
        let tall = self.long(face.line());
        let at = self.at(at);
        let x = match align {
            Align::Start => at.x,
            Align::Middle => at.x - line.width() / 2.,
            Align::End => at.x - line.width(),
        };
        let origin = point(x, at.y - tall / 2.);
        if let Err(error) = line.paint(origin, tall, TextAlign::Left, None, window, cx) {
            tracing::debug!(%error, "a word of a drawing was not painted");
        }
    }
}

fn late(drawn: f32) -> f32 {
    ((drawn - 0.6) / 0.4).clamp(0.0, 1.0)
}

fn grown(area: Area, end: ade_draw::Side, share: f32) -> Area {
    use ade_draw::Side::{Bottom, Every, Left, Right, Top};
    match end {
        Top | Every => {
            let height = area.height * share;
            Area::new(area.x, area.bottom() - height, area.width, height)
        }
        Bottom => Area::new(area.x, area.y, area.width, area.height * share),
        Right => Area::new(area.x, area.y, area.width * share, area.height),
        Left => {
            let width = area.width * share;
            Area::new(area.right() - width, area.y, width, area.height)
        }
    }
}

pub(crate) fn trimmed(points: &[Spot], share: f32) -> Vec<Spot> {
    if share >= 1.0 {
        return points.to_vec();
    }
    let whole: f32 = points.windows(2).map(|pair| pair[0].from(pair[1])).sum();
    let mut left = whole * share.max(0.0);
    let mut kept: Vec<Spot> = points.first().into_iter().copied().collect();
    for pair in points.windows(2) {
        let long = pair[0].from(pair[1]);
        if long <= left {
            kept.push(pair[1]);
            left -= long;
            continue;
        }
        let share = left / long.max(0.01);
        kept.push(Spot::new(
            pair[0].x + (pair[1].x - pair[0].x) * share,
            pair[0].y + (pair[1].y - pair[0].y) * share,
        ));
        break;
    }
    kept
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_line_is_drawn_from_its_start_to_its_end() {
        let bend = [
            Spot::new(0.0, 0.0),
            Spot::new(0.0, 10.0),
            Spot::new(10.0, 10.0),
        ];
        assert_eq!(
            trimmed(&bend, 0.25),
            [Spot::new(0.0, 0.0), Spot::new(0.0, 5.0)]
        );
        assert_eq!(trimmed(&bend, 0.75)[2], Spot::new(5.0, 10.0));
        assert_eq!(trimmed(&bend, 1.0), bend);
    }
}
