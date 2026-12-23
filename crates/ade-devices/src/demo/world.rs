use super::Screen;
use super::canvas::{HEIGHT, LONGEST_WAY, WIDTH, list_on};
use crate::live::{Phase, Place, Touch, Turn};

const SLOP: f32 = 24.0;
const SLOWING: f32 = 0.95;
const REST: f32 = 0.6;
const FRESH: f32 = 0.6;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub(super) struct Look {
    pub dark: bool,
    pub short: bool,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(super) struct Scene {
    pub screen: Screen,
    pub look: Look,
    pub offset: f32,
    pub turn: Turn,
    pub locked: bool,
}

impl Scene {
    pub(super) fn of(screen: Screen) -> Self {
        Self {
            screen,
            ..Self::default()
        }
    }

    pub(super) fn is_turned(&self) -> bool {
        self.turn.is_sideways()
    }

    fn size(&self) -> (f32, f32) {
        let (width, height) = (WIDTH as f32, HEIGHT as f32);
        if self.is_turned() {
            (height, width)
        } else {
            (width, height)
        }
    }
}

#[derive(Clone, Copy, Debug)]
struct Finger {
    from: (f32, f32),
    at: (f32, f32),
    on_the_list: bool,
    moved: bool,
}

#[derive(Debug, Default)]
pub(super) struct World {
    pub scene: Scene,
    finger: Option<Finger>,
    speed: f32,
    beaten_at: f32,
}

impl World {
    pub(super) fn go(&mut self, screen: Screen) {
        let Scene { turn, look, .. } = self.scene;
        self.scene = Scene {
            turn,
            look,
            ..Scene::of(screen)
        };
        self.finger = None;
        self.speed = 0.0;
        self.beaten_at = 0.0;
    }

    pub(super) fn turn(&mut self) {
        self.scene.turn = if self.scene.is_turned() {
            Turn::Upright
        } else {
            Turn::Quarter
        };
        self.scroll_to(self.scene.offset);
    }

    pub(super) fn scroll_by(&mut self, by: f32) {
        if self.scene.screen == Screen::Trips {
            self.scroll_to(self.scene.offset + by);
        }
    }

    pub(super) fn touch(&mut self, touch: Touch) {
        let at = self.pixel(touch.first);
        match touch.phase {
            Phase::Down => {
                self.speed = 0.0;
                self.beaten_at = self.scene.offset;
                self.finger = Some(Finger {
                    from: at,
                    at,
                    on_the_list: self.is_on_the_list(at),
                    moved: false,
                });
            }
            Phase::Move => self.drag(at),
            Phase::Up => {
                self.drag(at);
                if let Some(finger) = self.finger.take() {
                    self.lift(finger);
                }
            }
            Phase::Cancel => {
                self.finger = None;
                self.speed = 0.0;
            }
        }
    }

    pub(super) fn beat(&mut self) -> bool {
        if self.finger.is_some() {
            let now = self.scene.offset - self.beaten_at;
            self.speed += (now - self.speed) * FRESH;
            self.beaten_at = self.scene.offset;
            return true;
        }
        if self.speed == 0.0 {
            return false;
        }
        let before = self.scene.offset;
        self.scroll_to(before + self.speed);
        self.speed *= SLOWING;
        if self.speed.abs() < REST || self.scene.offset == before {
            self.speed = 0.0;
        }
        self.speed != 0.0
    }

    fn drag(&mut self, at: (f32, f32)) {
        let Some(finger) = &mut self.finger else {
            return;
        };
        let down = at.1 - finger.at.1;
        finger.at = at;
        let far = (at.0 - finger.from.0).hypot(at.1 - finger.from.1) > SLOP;
        finger.moved |= far;
        if finger.on_the_list && finger.moved {
            self.scroll_to(self.scene.offset - down);
        }
    }

    fn lift(&mut self, finger: Finger) {
        let across = finger.at.0 - finger.from.0;
        let down = finger.at.1 - finger.from.1;
        if !finger.moved {
            self.speed = 0.0;
            self.go(self.scene.screen.next());
        } else if !finger.on_the_list || across.abs() > down.abs() {
            let screen = self.scene.screen;
            self.go(if across > 0.0 {
                screen.previous()
            } else {
                screen.next()
            });
        }
    }

    fn scroll_to(&mut self, offset: f32) {
        let most = LONGEST_WAY - list_on(self.scene.turn).len() as f32;
        self.scene.offset = offset.clamp(0.0, most);
    }

    fn is_on_the_list(&self, at: (f32, f32)) -> bool {
        let list = list_on(self.scene.turn);
        self.scene.screen == Screen::Trips
            && !self.scene.locked
            && (list.start as f32..list.end as f32).contains(&at.1)
    }

    fn pixel(&self, at: Place) -> (f32, f32) {
        let size = self.scene.size();
        (at.x * size.0, at.y * size.1)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn on_trips() -> World {
        let mut world = World::default();
        world.go(Screen::Trips);
        world
    }

    fn touch(world: &mut World, phase: Phase, y: f32) {
        world.touch(Touch::one(phase, Place::new(0.5, y)));
    }

    #[test]
    fn the_list_goes_with_the_finger_and_runs_on_after_it() {
        let mut world = on_trips();
        touch(&mut world, Phase::Down, 0.8);
        for step in 1..=10 {
            touch(&mut world, Phase::Move, 0.8 - step as f32 * 0.02);
            assert!(world.beat());
        }
        let under_the_finger = world.scene.offset;
        assert!((under_the_finger - 0.2 * HEIGHT as f32).abs() < 2.0);
        touch(&mut world, Phase::Up, 0.6);
        let mut beats = 0;
        while world.beat() {
            beats += 1;
            assert!(beats < 400, "the list never comes to rest");
        }
        assert!(world.scene.offset > under_the_finger + 100.0);
        assert_eq!(world.scene.screen, Screen::Trips);
    }

    #[test]
    fn a_cancelled_touch_presses_nothing_and_a_tap_goes_on() {
        let mut world = World::default();
        touch(&mut world, Phase::Down, 0.5);
        world.touch(Touch::one(Phase::Cancel, Place::MIDDLE));
        assert_eq!(world.scene.screen, Screen::SignIn);
        assert!(!world.beat());
        touch(&mut world, Phase::Down, 0.5);
        touch(&mut world, Phase::Up, 0.5);
        assert_eq!(world.scene.screen, Screen::FaceId);
    }

    #[test]
    fn the_list_ends_where_the_trips_end() {
        let mut world = on_trips();
        world.scroll_by(1e6);
        let end = world.scene.offset;
        world.scroll_by(10.0);
        assert_eq!(world.scene.offset, end);
        world.scroll_by(-1e6);
        assert_eq!(world.scene.offset, 0.0);
    }
}
