#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Place {
    pub x: f32,
    pub y: f32,
}

impl Place {
    pub const MIDDLE: Place = Place { x: 0.5, y: 0.5 };

    pub fn new(x: f32, y: f32) -> Self {
        Self { x, y }
    }

    pub fn inside(self) -> Self {
        Self {
            x: self.x.clamp(0.0, 1.0),
            y: self.y.clamp(0.0, 1.0),
        }
    }

    pub fn is_inside(self) -> bool {
        self == self.inside()
    }

    pub fn moved(self, by: (f32, f32)) -> Self {
        Self {
            x: self.x + by.0,
            y: self.y + by.1,
        }
    }

    pub fn mirrored_through(self, middle: Place) -> Self {
        Self {
            x: 2.0 * middle.x - self.x,
            y: 2.0 * middle.y - self.y,
        }
    }

    pub fn on(self, size: (i32, i32)) -> (i32, i32) {
        let at = |share: f32, side: i32| {
            let spot = (share.clamp(0.0, 1.0) * side as f32).round() as i32;
            spot.min(side - 1).max(0)
        };
        (at(self.x, size.0), at(self.y, size.1))
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Area {
    pub left: f32,
    pub top: f32,
    pub width: f32,
    pub height: f32,
}

impl Area {
    pub fn spot(at: Place) -> Self {
        Self {
            left: at.x,
            top: at.y,
            ..Self::default()
        }
    }

    pub fn center(self) -> Place {
        Place::new(self.left + self.width / 2.0, self.top + self.height / 2.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_share_of_the_picture_lands_on_the_device_point() {
        assert_eq!(Place::MIDDLE.on((402, 874)), (201, 437));
        assert_eq!(Place::new(1.0, 1.0).on((1280, 2856)), (1279, 2855));
        assert_eq!(Place::new(-0.2, 2.0).on((100, 100)), (0, 99));
    }

    #[test]
    fn a_second_finger_mirrors_the_first() {
        let first = Place::new(0.25, 0.75);
        assert_eq!(
            first.mirrored_through(Place::MIDDLE),
            Place::new(0.75, 0.25)
        );
        assert!(!Place::new(1.2, 0.5).is_inside());
        assert_eq!(Place::new(1.2, 0.5).inside(), Place::new(1.0, 0.5));
    }
}
