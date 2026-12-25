use ade_core::Toil;
use gpui_kit::prelude::*;
use gpui_kit::{
    Bounds, Canvas, Hsla, LineCap, LineJoin, PathBuilder, PathStyle, Pixels, Point, StrokeOptions,
    Window, canvas, fill, outline, point, px, size,
};

use crate::tokens::size::DOT;

const GRID: f32 = 24.0;
const THICK: f32 = 4.5;
const DOTS: [f32; 3] = [3.2, 12.0, 20.8];
const DOT_WIDE: f32 = 3.2;
const SQUARE: (f32, f32, f32) = (1.15, 21.7, 4.75);
const READ: [[(f32, f32); 2]; 2] = [[(2.5, 7.5), (21.5, 7.5)], [(2.5, 16.5), (13.5, 16.5)]];
const WRITTEN: [(f32, f32); 2] = [(4.5, 19.5), (19.5, 4.5)];

struct Field {
    origin: Point<Pixels>,
    unit: f32,
    ink: Hsla,
}

impl Field {
    fn long(&self, length: f32) -> Pixels {
        px(length * self.unit)
    }

    fn at(&self, (x, y): (f32, f32)) -> Point<Pixels> {
        self.origin + point(self.long(x), self.long(y))
    }

    fn line(&self, [from, to]: [(f32, f32); 2], window: &mut Window) {
        let style = PathStyle::Stroke(StrokeOptions {
            line_width: f32::from(self.long(THICK)),
            line_cap: LineCap::Round,
            line_join: LineJoin::Round,
            ..StrokeOptions::default()
        });
        let mut path = PathBuilder::stroke(self.long(THICK)).with_style(style);
        path.move_to(self.at(from));
        path.line_to(self.at(to));
        if let Ok(path) = path.build() {
            window.paint_path(path, self.ink);
        }
    }

    fn dot(&self, x: f32, window: &mut Window) {
        let radius = self.long(DOT_WIDE);
        let corner = self.at((x, GRID / 2.0)) - point(radius, radius);
        let bounds = Bounds::new(corner, size(radius * 2.0, radius * 2.0));
        window.paint_quad(fill(bounds, self.ink).corner_radii(radius));
    }

    fn square(&self, window: &mut Window) {
        let (from, long, corner) = SQUARE;
        let bounds = Bounds::new(
            self.at((from, from)),
            size(self.long(long), self.long(long)),
        );
        let square = outline(bounds, self.ink, gpui_kit::BorderStyle::Solid);
        window.paint_quad(
            square
                .corner_radii(self.long(corner))
                .border_widths(self.long(THICK)),
        );
    }
}

pub fn small_sign(toil: Toil, ink: Hsla) -> Canvas<()> {
    canvas(
        |_, _, _| (),
        move |bounds, (), window, _| {
            let field = Field {
                origin: bounds.origin,
                unit: f32::from(bounds.size.width) / GRID,
                ink,
            };
            match toil {
                Toil::Reads => READ.iter().for_each(|line| field.line(*line, window)),
                Toil::Writes => field.line(WRITTEN, window),
                Toil::Checks => field.square(window),
                Toil::Thinks | Toil::Waits => DOTS.iter().for_each(|x| field.dot(*x, window)),
            }
        },
    )
    .flex_none()
    .size(DOT)
}
