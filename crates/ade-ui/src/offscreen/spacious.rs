use std::rc::Rc;
use std::time::Duration;

use anyhow::Result;
use gpui_kit::{Bounds, DisplayId, Pixels, PlatformDisplay, Size, px};
use uuid::Uuid;

const ROOM: Size<Pixels> = Size {
    width: px(2_560.),
    height: px(1_600.),
};

#[derive(Debug)]
pub struct Spacious(Rc<dyn PlatformDisplay>);

impl Spacious {
    pub fn over(real: Rc<dyn PlatformDisplay>) -> Rc<dyn PlatformDisplay> {
        Rc::new(Self(real))
    }
}

impl PlatformDisplay for Spacious {
    fn id(&self) -> DisplayId {
        self.0.id()
    }

    fn uuid(&self) -> Result<Uuid> {
        self.0.uuid()
    }

    fn bounds(&self) -> Bounds<Pixels> {
        let real = self.0.bounds();
        Bounds::centered_at(real.center(), ROOM.max(&real.size))
    }

    fn refresh_interval(&self) -> Option<Duration> {
        self.0.refresh_interval()
    }
}

#[cfg(test)]
mod tests {
    use gpui_kit::{point, size};

    use super::*;

    #[derive(Debug)]
    struct Real(Size<Pixels>);

    impl PlatformDisplay for Real {
        fn id(&self) -> DisplayId {
            DisplayId::new(7)
        }

        fn uuid(&self) -> Result<Uuid> {
            Ok(Uuid::nil())
        }

        fn bounds(&self) -> Bounds<Pixels> {
            Bounds::new(point(px(0.), px(0.)), self.0)
        }

        fn refresh_interval(&self) -> Option<Duration> {
            None
        }
    }

    #[test]
    fn a_small_screen_has_room_for_a_large_window_around_the_same_centre() {
        let small = size(px(1_024.), px(768.));
        let told = Spacious::over(Rc::new(Real(small)));
        assert_eq!(told.visible_bounds().size, ROOM);
        assert_eq!(told.bounds().center(), point(px(512.), px(384.)));
        assert_eq!(told.id(), DisplayId::new(7));
        let large = size(px(3_840.), px(2_160.));
        let told = Spacious::over(Rc::new(Real(large)));
        assert_eq!(told.bounds().size, large);
    }
}
