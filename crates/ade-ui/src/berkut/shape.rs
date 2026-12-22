use gpui_kit::{Path, PathBuilder, Pixels, Point, point, px};

type Spot = (f32, f32);

const VIEW: f32 = 428.0;
const CORNER: Spot = (56.0, 48.0);
const NECK: Spot = (200.0, 430.0);
pub const PUPIL: Spot = (299.0, 180.0);
const LARGE_EYE: f32 = 1.22;
const SMALL: f32 = 28.0;

#[derive(Clone, Copy, Default)]
pub struct Stance {
    pub tilt: f32,
    pub sway: [f32; 3],
}

#[derive(Clone, Copy)]
pub struct Frame {
    origin: Point<Pixels>,
    scale: f32,
    stance: Stance,
}

impl Frame {
    pub fn new(origin: Point<Pixels>, side: Pixels, stance: Stance) -> Self {
        Self {
            origin,
            scale: f32::from(side) / VIEW,
            stance,
        }
    }

    pub fn at(&self, (x, y): Spot) -> Point<Pixels> {
        let (sin, cos) = self.stance.tilt.to_radians().sin_cos();
        let (across, down) = (x - NECK.0, y - NECK.1);
        self.flat((
            NECK.0 + across * cos - down * sin,
            NECK.1 + across * sin + down * cos,
        ))
    }

    fn flat(&self, (x, y): Spot) -> Point<Pixels> {
        self.origin + point(self.long(x - CORNER.0), self.long(y - CORNER.1))
    }

    pub fn long(&self, length: f32) -> Pixels {
        px(length * self.scale)
    }

    pub fn is_small(&self) -> bool {
        self.scale * VIEW < SMALL
    }

    pub fn head(&self) -> Option<Path> {
        let [front, middle, back] = self.stance.sway;
        let mut path = PathBuilder::fill();
        let curve = |path: &mut PathBuilder, first: Spot, second: Spot, to: Spot| {
            path.cubic_bezier_to(self.at(to), self.at(first), self.at(second));
        };
        path.move_to(self.at((92.0, 232.0)));
        curve(&mut path, (92.0, 130.0), (174.0, 54.0), (278.0, 54.0));
        curve(&mut path, (388.0, 54.0), (466.0, 132.0), (466.0, 238.0));
        curve(&mut path, (466.0, 270.0), (460.0, 296.0), (447.0, 322.0));
        curve(&mut path, (440.0, 288.0), (416.0, 266.0), (380.0, 266.0));
        path.line_to(self.at((318.0, 266.0)));
        curve(&mut path, (303.0, 266.0), (295.0, 274.0), (297.0, 288.0));
        curve(&mut path, (301.0, 334.0), (320.0, 370.0), (350.0, 400.0));
        path.line_to(self.at((262.0 + front, 470.0)));
        path.line_to(self.at((262.0, 404.0)));
        path.line_to(self.at((170.0 + middle, 470.0)));
        path.line_to(self.at((170.0, 398.0)));
        path.line_to(self.at((74.0 + back, 458.0)));
        curve(&mut path, (88.0, 400.0), (92.0, 330.0), (92.0, 232.0));
        path.close();
        self.trace_eye(&mut path);
        path.build().ok()
    }

    pub fn eye(&self) -> Option<Path> {
        let mut path = PathBuilder::fill();
        self.trace_eye(&mut path);
        path.build().ok()
    }

    pub fn beam(&self, aim: f32, spread: f32, reach: f32) -> Option<Path> {
        let edge = |degrees: f32| {
            let (sin, cos) = degrees.to_radians().sin_cos();
            self.flat((PUPIL.0 + cos * reach, PUPIL.1 + sin * reach))
        };
        let mut path = PathBuilder::fill();
        path.move_to(self.at(PUPIL));
        path.line_to(edge(aim - spread));
        path.line_to(edge(aim + spread));
        path.close();
        path.build().ok()
    }

    fn trace_eye(&self, path: &mut PathBuilder) {
        let large = if self.is_small() { LARGE_EYE } else { 1.0 };
        let spot = |(x, y): Spot| {
            self.at((
                PUPIL.0 + (x - PUPIL.0) * large,
                PUPIL.1 + (y - PUPIL.1) * large,
            ))
        };
        path.move_to(spot((250.0, 152.0)));
        path.line_to(spot((350.0, 176.0)));
        path.cubic_bezier_to(
            spot((288.0, 214.0)),
            spot((343.4, 203.6)),
            spot((315.6, 220.6)),
        );
        path.cubic_bezier_to(
            spot((250.0, 152.0)),
            spot((260.4, 207.4)),
            spot((243.4, 179.6)),
        );
        path.close();
    }
}
