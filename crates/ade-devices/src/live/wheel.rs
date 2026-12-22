use std::time::{Duration, Instant};

use super::Grip;
use super::hand::{Act, Phase, Roll, Touch, Wheel};
use super::place::Place;

const NOTCH_REST: Duration = Duration::from_millis(90);
const HELD_REST: Duration = Duration::from_secs(3);
const EDGE: f32 = 0.06;

struct Drag {
    at: Place,
    quiet_at: Instant,
}

#[derive(Default)]
pub(super) struct Fingers {
    down: Option<Touch>,
    drag: Option<Drag>,
}

impl Fingers {
    pub(super) fn quiet_at(&self) -> Option<Instant> {
        self.drag.as_ref().map(|drag| drag.quiet_at)
    }

    pub(super) fn sorted(&mut self, act: Act, grip: &Grip) -> Vec<Act> {
        match act {
            Act::Touch(touch) => self.touched(touch, grip.fingers),
            Act::Wheel(wheel) if !grip.wheels => self.dragged(wheel),
            Act::Hover(_) if !grip.hovers || self.down.is_some() => Vec::new(),
            other => {
                let mut acts = self.rested();
                acts.push(other);
                acts
            }
        }
    }

    pub(super) fn rested(&mut self) -> Vec<Act> {
        self.drag
            .take()
            .map(|drag| Act::Touch(Touch::one(Phase::Up, drag.at)))
            .into_iter()
            .collect()
    }

    pub(super) fn lifted(&mut self) -> Vec<Act> {
        let mut acts = self.rested();
        acts.extend(self.down.take().map(|down| {
            Act::Touch(Touch {
                phase: Phase::Cancel,
                ..down
            })
        }));
        acts
    }

    fn touched(&mut self, mut touch: Touch, most: u8) -> Vec<Act> {
        if most < 2 {
            touch.second = None;
        }
        match touch.phase {
            Phase::Down => {
                let mut acts = self.lifted();
                self.down = Some(touch);
                acts.push(Act::Touch(touch));
                acts
            }
            Phase::Move | Phase::Up => {
                let Some(down) = self.down.take() else {
                    return Vec::new();
                };
                touch.second = down.second.map(|kept| touch.second.unwrap_or(kept));
                if touch.phase == Phase::Move {
                    self.down = Some(touch);
                }
                vec![Act::Touch(touch)]
            }
            Phase::Cancel => self.lifted(),
        }
    }

    fn dragged(&mut self, wheel: Wheel) -> Vec<Act> {
        let rest = match wheel.roll {
            Roll::Notch => NOTCH_REST,
            Roll::Held => HELD_REST,
            Roll::LetGo => return self.rested(),
            Roll::Coasting => return Vec::new(),
        };
        if self.down.is_some() || wheel.by == (0.0, 0.0) {
            return Vec::new();
        }
        let mut acts = Vec::new();
        let left_the_screen = self
            .drag
            .as_ref()
            .is_some_and(|drag| !has_room(drag.at.moved(wheel.by)));
        if left_the_screen {
            acts.extend(self.rested());
        }
        let from = match &self.drag {
            Some(drag) => drag.at,
            None => {
                let start = start_of(wheel);
                acts.push(Act::Touch(Touch::one(Phase::Down, start)));
                start
            }
        };
        let to = from.moved(wheel.by).inside();
        acts.push(Act::Touch(Touch::one(Phase::Move, to)));
        self.drag = Some(Drag {
            at: to,
            quiet_at: Instant::now() + rest,
        });
        acts
    }
}

fn has_room(at: Place) -> bool {
    let free = EDGE..=1.0 - EDGE;
    free.contains(&at.x) && free.contains(&at.y)
}

fn start_of(wheel: Wheel) -> Place {
    let along = |at: f32, by: f32| {
        let at = at.clamp(EDGE, 1.0 - EDGE);
        if has_room(Place::new(0.5, at + by)) {
            at
        } else if by > 0.0 {
            2.0 * EDGE
        } else {
            1.0 - 2.0 * EDGE
        }
    };
    Place::new(along(wheel.at.x, wheel.by.0), along(wheel.at.y, wheel.by.1))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn grip(fingers: u8, wheels: bool, hovers: bool) -> Grip {
        Grip {
            fingers,
            wheels,
            hovers,
            ..Grip::default()
        }
    }

    fn roll(by: f32, roll: Roll) -> Act {
        Act::Wheel(Wheel {
            at: Place::MIDDLE,
            by: (0.0, by),
            roll,
        })
    }

    fn phases(acts: &[Act]) -> Vec<Phase> {
        acts.iter()
            .filter_map(|act| match act {
                Act::Touch(touch) => Some(touch.phase),
                _ => None,
            })
            .collect()
    }

    #[test]
    fn the_wheel_drags_a_finger_that_is_lifted_when_the_hand_leaves_the_trackpad() {
        let phone = grip(2, false, false);
        let mut fingers = Fingers::default();
        let first = fingers.sorted(roll(0.05, Roll::Held), &phone);
        assert_eq!(phases(&first), [Phase::Down, Phase::Move]);
        assert_eq!(
            phases(&fingers.sorted(roll(0.05, Roll::Held), &phone)),
            [Phase::Move]
        );
        assert!(fingers.quiet_at().is_some());
        assert_eq!(
            phases(&fingers.sorted(roll(0.0, Roll::LetGo), &phone)),
            [Phase::Up]
        );
        assert!(
            fingers
                .sorted(roll(0.05, Roll::Coasting), &phone)
                .is_empty(),
            "the device has its own inertia"
        );
        assert_eq!(fingers.quiet_at(), None);
    }

    #[test]
    fn a_drag_that_leaves_the_screen_starts_again_on_the_other_side() {
        let phone = grip(2, false, false);
        let mut fingers = Fingers::default();
        for _ in 0..4 {
            fingers.sorted(roll(0.1, Roll::Held), &phone);
        }
        let again = fingers.sorted(roll(0.1, Roll::Held), &phone);
        assert_eq!(phases(&again), [Phase::Up, Phase::Down, Phase::Move]);
        let Some(Act::Touch(down)) = again.get(1) else {
            panic!("no finger came down");
        };
        assert!(has_room(down.first));
    }

    #[test]
    fn a_page_gets_the_wheel_as_it_is() {
        let page = grip(1, true, true);
        let mut fingers = Fingers::default();
        let act = roll(0.05, Roll::Coasting);
        assert_eq!(fingers.sorted(act.clone(), &page), [act]);
    }

    #[test]
    fn fingers_are_always_lifted_once() {
        let phone = grip(2, false, false);
        let mut fingers = Fingers::default();
        let two = |phase| {
            Act::Touch(Touch::two(
                phase,
                Place::new(0.2, 0.2),
                Place::new(0.8, 0.8),
            ))
        };
        let one = |phase| Act::Touch(Touch::one(phase, Place::MIDDLE));
        assert!(fingers.sorted(one(Phase::Move), &phone).is_empty());
        assert!(fingers.sorted(one(Phase::Up), &phone).is_empty());
        fingers.sorted(two(Phase::Down), &phone);
        let up = fingers.sorted(one(Phase::Up), &phone);
        let Some(Act::Touch(up)) = up.first() else {
            panic!("the fingers stayed down");
        };
        assert_eq!(up.second, Some(Place::new(0.8, 0.8)));
        assert!(fingers.lifted().is_empty());

        fingers.sorted(one(Phase::Down), &phone);
        assert_eq!(
            phases(&fingers.sorted(one(Phase::Down), &phone)),
            [Phase::Cancel, Phase::Down]
        );
        assert_eq!(phases(&fingers.lifted()), [Phase::Cancel]);
    }

    #[test]
    fn a_device_of_one_finger_never_sees_the_second() {
        let mut fingers = Fingers::default();
        let two = Touch::two(Phase::Down, Place::MIDDLE, Place::new(0.8, 0.8));
        let sent = fingers.sorted(Act::Touch(two), &grip(1, false, false));
        assert_eq!(sent, [Act::Touch(Touch::one(Phase::Down, Place::MIDDLE))]);
    }
}
