use ade_draw::{Figure, Point as Spot};
use gpui_kit::{Pixels, Point};

use crate::tokens::drawing;

const LARGEST_FIT: f32 = 2.0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct View {
    pub scale: f32,
    pub x: f32,
    pub y: f32,
}

impl View {
    pub(super) fn fitting(figure: &Figure, room: (f32, f32)) -> Self {
        let air = f32::from(drawing::LARGE_ROOM);
        let (wide, tall) = ((room.0 - air).max(40.0), (room.1 - air).max(40.0));
        let scale = (wide / figure.width.max(1.0))
            .min(tall / figure.height.max(1.0))
            .min(LARGEST_FIT);
        Self {
            scale,
            x: (room.0 - figure.width * scale) / 2.0,
            y: (room.1 - figure.height * scale) / 2.0,
        }
    }

    pub(super) fn zoomed(self, by: f32, at: (f32, f32)) -> Self {
        let scale = (self.scale * by).clamp(drawing::ZOOM.start, drawing::ZOOM.end);
        let by = scale / self.scale;
        Self {
            scale,
            x: at.0 - (at.0 - self.x) * by,
            y: at.1 - (at.1 - self.y) * by,
        }
    }

    pub(super) fn moved(self, x: f32, y: f32) -> Self {
        Self {
            x: self.x + x,
            y: self.y + y,
            ..self
        }
    }

    pub(super) fn within(self, at: Point<Pixels>) -> Spot {
        Spot::new(
            (f32::from(at.x) - self.x) / self.scale,
            (f32::from(at.y) - self.y) / self.scale,
        )
    }
}

#[cfg(test)]
mod tests {
    use gpui_kit::{point, px};

    use super::*;

    #[test]
    fn what_is_under_the_pointer_stays_there_while_one_zooms() {
        let view = View {
            scale: 1.0,
            x: 10.0,
            y: 20.0,
        };
        let at = point(px(110.), px(70.));
        let before = view.within(at);
        let zoomed = view.zoomed(1.7, (110.0, 70.0));
        let after = zoomed.within(at);
        assert!((before.x - after.x).abs() < 0.01 && (before.y - after.y).abs() < 0.01);
        assert_eq!(view.zoomed(1000.0, (0.0, 0.0)).scale, drawing::ZOOM.end);
    }

    #[test]
    fn a_drawing_is_shown_whole_and_in_the_middle() {
        let figure = Figure {
            width: 600.0,
            height: 300.0,
            ..Figure::default()
        };
        let view = View::fitting(&figure, (1256.0, 856.0));
        assert_eq!(view.scale, 2.0);
        assert_eq!((view.x, view.y), (28.0, 128.0));
        let small = View::fitting(&figure, (356.0, 856.0));
        assert_eq!(small.scale, 0.5);
    }
}
